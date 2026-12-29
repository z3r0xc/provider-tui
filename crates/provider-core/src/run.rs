use crate::{
    api::{
        ApiError, CheckOptions, ModelMetrics, ModelProgress, build_client, fetch_models, test_model,
    },
    config::Provider,
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{
    runtime::Handle,
    sync::{Semaphore, mpsc},
    task::JoinHandle,
};

#[derive(Clone, Debug)]
pub struct RunOptions {
    pub filters: Vec<String>,
    pub prompt: String,
    pub max_tokens: u32,
    pub concurrency: usize,
    pub timeout: Duration,
}

impl Default for RunOptions {
    fn default() -> Self {
        Self {
            filters: Vec::new(),
            prompt: "Напиши один короткий абзац о будущем искусственного интеллекта.".into(),
            max_tokens: 128,
            concurrency: 3,
            timeout: Duration::from_secs(120),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunStatus {
    Waiting,
    Running,
    Done,
    Error,
}

#[derive(Clone, Debug)]
pub struct ResultEntry {
    pub provider: String,
    pub model: String,
    pub status: RunStatus,
    pub metrics: ModelMetrics,
    pub error: Option<ApiError>,
    pub started_at: Option<Instant>,
    pub last_chunk_at: Option<Instant>,
}

impl ResultEntry {
    pub fn new(provider: String, model: String) -> Self {
        Self {
            provider,
            model,
            status: RunStatus::Waiting,
            metrics: ModelMetrics::default(),
            error: None,
            started_at: None,
            last_chunk_at: None,
        }
    }

    pub fn is_terminal(&self) -> bool {
        matches!(self.status, RunStatus::Done | RunStatus::Error)
    }
}

#[derive(Debug)]
pub enum ApiEvent {
    ModelsLoaded {
        generation: u64,
        provider: String,
        result: Result<Vec<String>, ApiError>,
    },
    ModelStarted {
        generation: u64,
        provider: String,
        model: String,
    },
    ModelChunk {
        generation: u64,
        provider: String,
        model: String,
        chunks: u64,
        ttft: Option<Duration>,
    },
    ModelFinished {
        generation: u64,
        provider: String,
        model: String,
        result: Result<ModelMetrics, ApiError>,
    },
}

impl ApiEvent {
    pub fn generation(&self) -> u64 {
        match self {
            Self::ModelsLoaded { generation, .. }
            | Self::ModelStarted { generation, .. }
            | Self::ModelChunk { generation, .. }
            | Self::ModelFinished { generation, .. } => *generation,
        }
    }
}

#[derive(Default)]
pub struct RunState {
    pub results: Vec<ResultEntry>,
    pub started_at: Option<Instant>,
    providers: Vec<Provider>,
    options: RunOptions,
    generation: u64,
    handle: Option<Handle>,
    tasks: Vec<JoinHandle<()>>,
    api_tx: Option<mpsc::UnboundedSender<ApiEvent>>,
    client: Option<reqwest::Client>,
    discovery: Vec<Option<Result<Vec<String>, ApiError>>>,
    discovery_remaining: usize,
}

impl RunState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn start(
        &mut self,
        handle: &Handle,
        providers: &[Provider],
        options: RunOptions,
    ) -> Option<mpsc::UnboundedReceiver<ApiEvent>> {
        self.cancel();
        let generation = self.generation;
        let (tx, rx) = mpsc::unbounded_channel();
        self.results.clear();
        self.started_at = Some(Instant::now());
        self.options = options;
        self.providers = providers.to_vec();
        self.handle = Some(handle.clone());
        self.discovery = vec![None; providers.len()];
        self.discovery_remaining = providers.len();
        self.api_tx = Some(tx.clone());
        if providers.is_empty() {
            return Some(rx);
        }

        match build_client(self.options.timeout) {
            Ok(client) => self.client = Some(client),
            Err(error) => {
                for provider in providers {
                    let _ = tx.send(ApiEvent::ModelsLoaded {
                        generation,
                        provider: provider.name.clone(),
                        result: Err(error.clone()),
                    });
                }
                return Some(rx);
            }
        }

        for provider in providers {
            let client = self.client.as_ref().unwrap().clone();
            let filters = self.options.filters.clone();
            let tx = tx.clone();
            let provider = provider.clone();
            self.tasks.push(handle.spawn(async move {
                let result = fetch_models(&client, &provider, &filters).await;
                let _ = tx.send(ApiEvent::ModelsLoaded {
                    generation,
                    provider: provider.name,
                    result,
                });
            }));
        }
        Some(rx)
    }

    pub fn apply(&mut self, event: ApiEvent) {
        if event.generation() != self.generation {
            return;
        }
        match event {
            ApiEvent::ModelsLoaded {
                provider, result, ..
            } => {
                self.apply_models_loaded(provider, result);
            }
            ApiEvent::ModelStarted {
                provider, model, ..
            } => {
                self.apply_model_started(&provider, &model);
            }
            ApiEvent::ModelChunk {
                provider,
                model,
                chunks,
                ttft,
                ..
            } => {
                self.apply_model_chunk(&provider, &model, chunks, ttft);
            }
            ApiEvent::ModelFinished {
                provider,
                model,
                result,
                ..
            } => {
                self.apply_model_finished(&provider, &model, result);
            }
        }
    }

    fn apply_model_started(&mut self, provider: &str, model: &str) {
        if let Some(row) = self.result_mut(provider, model) {
            row.status = RunStatus::Running;
            row.started_at = Some(Instant::now());
            row.error = None;
        }
    }

    fn apply_model_chunk(
        &mut self,
        provider: &str,
        model: &str,
        chunks: u64,
        ttft: Option<Duration>,
    ) {
        if let Some(row) = self.result_mut(provider, model) {
            row.metrics.chunks = chunks;
            row.metrics.ttft = ttft;
            row.last_chunk_at = Some(Instant::now());
        }
    }

    fn apply_model_finished(
        &mut self,
        provider: &str,
        model: &str,
        result: Result<ModelMetrics, ApiError>,
    ) {
        if let Some(row) = self.result_mut(provider, model) {
            match result {
                Ok(metrics) => {
                    row.status = RunStatus::Done;
                    row.metrics = metrics;
                    row.error = None;
                }
                Err(error) => {
                    row.status = RunStatus::Error;
                    row.error = Some(error);
                }
            }
        }
    }

    fn result_mut(&mut self, provider: &str, model: &str) -> Option<&mut ResultEntry> {
        self.results
            .iter_mut()
            .find(|row| row.provider == provider && row.model == model)
    }

    fn apply_models_loaded(&mut self, provider: String, result: Result<Vec<String>, ApiError>) {
        let Some(index) = self.providers.iter().position(|item| item.name == provider) else {
            return;
        };
        if self.discovery.get(index).is_none_or(Option::is_some) {
            return;
        }
        if let Err(error) = &result {
            let mut row = ResultEntry::new(provider, "—".into());
            row.status = RunStatus::Error;
            row.error = Some(error.clone());
            self.results.push(row);
        }
        self.discovery[index] = Some(result);
        self.discovery_remaining = self.discovery_remaining.saturating_sub(1);
        if self.discovery_remaining == 0 {
            self.spawn_model_tasks();
        }
    }

    fn spawn_model_tasks(&mut self) {
        let groups: Vec<Vec<String>> = self
            .discovery
            .iter_mut()
            .map(|result| match result.take() {
                Some(Ok(models)) => models,
                _ => Vec::new(),
            })
            .collect();
        let queue = round_robin_models(&groups);
        for (provider, model) in &queue {
            self.results.push(ResultEntry::new(
                self.providers[*provider].name.clone(),
                model.clone(),
            ));
        }
        let Some(tx) = self.api_tx.clone() else {
            return;
        };
        let Some(client) = self.client.clone() else {
            return;
        };
        let Some(handle) = self.handle.clone() else {
            return;
        };
        let semaphore = Arc::new(Semaphore::new(self.options.concurrency.max(1)));
        let generation = self.generation;
        for (provider_index, model) in queue {
            let provider = self.providers[provider_index].clone();
            let client = client.clone();
            let semaphore = semaphore.clone();
            let tx = tx.clone();
            let options = CheckOptions {
                prompt: self.options.prompt.clone(),
                max_tokens: self.options.max_tokens,
            };
            self.tasks.push(handle.spawn(async move {
                let Ok(_permit) = semaphore.acquire_owned().await else {
                    return;
                };
                let _ = tx.send(ApiEvent::ModelStarted {
                    generation,
                    provider: provider.name.clone(),
                    model: model.clone(),
                });
                let (progress_tx, mut progress_rx) = mpsc::unbounded_channel();
                let mut check = Box::pin(test_model(
                    &client,
                    &provider,
                    &model,
                    &options,
                    &progress_tx,
                ));
                let result = loop {
                    tokio::select! {
                        result = &mut check => break result,
                        progress = progress_rx.recv() => {
                            forward_progress(progress, &provider.name, &model, &tx, generation);
                        }
                    }
                };
                drop(check);
                while let Ok(progress) = progress_rx.try_recv() {
                    forward_progress(Some(progress), &provider.name, &model, &tx, generation);
                }
                let _ = tx.send(ApiEvent::ModelFinished {
                    generation,
                    provider: provider.name,
                    model,
                    result,
                });
            }));
        }
    }

    pub fn cancel(&mut self) {
        self.generation = self
            .generation
            .checked_add(1)
            .expect("run generation exhausted");
        for task in self.tasks.drain(..) {
            task.abort();
        }
        self.api_tx = None;
        self.client = None;
        self.discovery.clear();
        self.discovery_remaining = 0;
        self.started_at = None;
    }

    pub fn is_finished(&self) -> bool {
        self.discovery_remaining == 0 && self.results.iter().all(ResultEntry::is_terminal)
    }

    pub fn pending(&self) -> usize {
        self.results
            .iter()
            .filter(|entry| !entry.is_terminal())
            .count()
    }

    pub fn elapsed(&self) -> Option<Duration> {
        self.started_at.map(|started| started.elapsed())
    }
}

fn forward_progress(
    progress: Option<ModelProgress>,
    provider: &str,
    model: &str,
    tx: &mpsc::UnboundedSender<ApiEvent>,
    generation: u64,
) {
    if let Some(ModelProgress::Chunk { chunks, ttft }) = progress {
        let _ = tx.send(ApiEvent::ModelChunk {
            generation,
            provider: provider.into(),
            model: model.into(),
            chunks,
            ttft,
        });
    }
}

pub fn round_robin_models(groups: &[Vec<String>]) -> Vec<(usize, String)> {
    let depth = groups.iter().map(Vec::len).max().unwrap_or(0);
    let mut queue = Vec::new();
    for model_index in 0..depth {
        for (provider_index, models) in groups.iter().enumerate() {
            if let Some(model) = models.get(model_index) {
                queue.push((provider_index, model.clone()));
            }
        }
    }
    queue
}
