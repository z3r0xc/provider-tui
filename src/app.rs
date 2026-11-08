use crate::{
    api::{
        ApiError, CheckOptions, ModelMetrics, ModelProgress, build_client, fetch_models, test_model,
    },
    config::{Provider, save_store},
};
use crossterm::event::{Event, EventStream, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use futures_util::{Stream, StreamExt};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{
    io,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{
    sync::{Semaphore, mpsc},
    task::JoinHandle,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Providers,
    Running,
    Details(usize),
    Summary,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppAction {
    None,
    Quit,
    StartRun,
    CancelRun,
    SaveConfig,
}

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

    fn is_terminal(&self) -> bool {
        matches!(self.status, RunStatus::Done | RunStatus::Error)
    }
}

#[derive(Clone, Debug)]
pub struct ProviderForm {
    pub name: String,
    pub base_url: String,
    pub api_key: String,
    pub active_field: usize,
    pub editing: Option<usize>,
    pub error: Option<String>,
}

impl ProviderForm {
    fn add() -> Self {
        Self {
            name: String::new(),
            base_url: String::new(),
            api_key: String::new(),
            active_field: 0,
            editing: None,
            error: None,
        }
    }

    fn edit(index: usize, provider: &Provider) -> Self {
        Self {
            name: provider.name.clone(),
            base_url: provider.base_url.clone(),
            api_key: provider.api_key.clone(),
            active_field: 0,
            editing: Some(index),
            error: None,
        }
    }

    fn active_value_mut(&mut self) -> &mut String {
        match self.active_field {
            0 => &mut self.name,
            1 => &mut self.base_url,
            _ => &mut self.api_key,
        }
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
    fn generation(&self) -> u64 {
        match self {
            Self::ModelsLoaded { generation, .. }
            | Self::ModelStarted { generation, .. }
            | Self::ModelChunk { generation, .. }
            | Self::ModelFinished { generation, .. } => *generation,
        }
    }
}

pub struct App {
    pub providers: Vec<Provider>,
    pub provider_cursor: usize,
    pub results: Vec<ResultEntry>,
    pub screen: Screen,
    pub form: Option<ProviderForm>,
    pub result_cursor: usize,
    pub confirm_delete: bool,
    pub scroll_offset: u16,
    pub options: RunOptions,
    pub run_started_at: Option<Instant>,
    config_path: PathBuf,
    selection: Vec<bool>,
    tasks: Vec<JoinHandle<()>>,
    api_tx: Option<mpsc::UnboundedSender<ApiEvent>>,
    client: Option<reqwest::Client>,
    discovery: Vec<Option<Result<Vec<String>, ApiError>>>,
    discovery_remaining: usize,
    run_generation: u64,
}

impl App {
    pub fn new(providers: Vec<Provider>, config_path: PathBuf, options: RunOptions) -> Self {
        let selection = vec![true; providers.len()];
        Self {
            providers,
            provider_cursor: 0,
            results: Vec::new(),
            screen: Screen::Providers,
            form: None,
            result_cursor: 0,
            confirm_delete: false,
            scroll_offset: 0,
            options,
            run_started_at: None,
            config_path,
            selection,
            tasks: Vec::new(),
            api_tx: None,
            client: None,
            discovery: Vec::new(),
            discovery_remaining: 0,
            run_generation: 0,
        }
    }

    pub fn is_selected(&self, index: usize) -> bool {
        self.selection.get(index).copied().unwrap_or(false)
    }

    fn is_quit_key(&self, key: &KeyEvent) -> bool {
        (key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c'))
            || (self.form.is_none() && key.modifiers.is_empty() && key.code == KeyCode::Char('q'))
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> AppAction {
        if key.kind == KeyEventKind::Release {
            return AppAction::None;
        }
        if self.is_quit_key(&key) {
            return AppAction::Quit;
        }
        if self.form.is_some() {
            return self.handle_form_key(key);
        }
        if self.confirm_delete {
            return self.handle_delete_key(key.code);
        }
        match self.screen.clone() {
            Screen::Providers => self.handle_provider_key(key),
            Screen::Running | Screen::Summary => self.handle_result_key(key),
            Screen::Details(_) => self.handle_details_key(key),
        }
    }

    fn handle_provider_key(&mut self, key: KeyEvent) -> AppAction {
        match key.code {
            KeyCode::Up | KeyCode::Down => {
                self.move_provider_cursor(key.code);
                AppAction::None
            }
            KeyCode::Char(' ') => {
                self.toggle_provider_selection();
                AppAction::None
            }
            KeyCode::Char('a') => {
                self.form = Some(ProviderForm::add());
                AppAction::None
            }
            KeyCode::Char('e') => {
                self.edit_selected_provider();
                AppAction::None
            }
            KeyCode::Char('d') => {
                self.request_provider_delete();
                AppAction::None
            }
            KeyCode::Enter => self.start_selected_run(),
            KeyCode::Char('q') => AppAction::Quit,
            _ => AppAction::None,
        }
    }

    fn move_provider_cursor(&mut self, code: KeyCode) {
        if code == KeyCode::Up {
            self.provider_cursor = self.provider_cursor.saturating_sub(1);
        } else if !self.providers.is_empty() {
            self.provider_cursor =
                (self.provider_cursor + 1).min(self.providers.len().saturating_sub(1));
        }
    }

    fn toggle_provider_selection(&mut self) {
        if let Some(selected) = self.selection.get_mut(self.provider_cursor) {
            *selected = !*selected;
        }
    }

    fn edit_selected_provider(&mut self) {
        if let Some(provider) = self.providers.get(self.provider_cursor) {
            self.form = Some(ProviderForm::edit(self.provider_cursor, provider));
        }
    }

    fn request_provider_delete(&mut self) {
        if !self.providers.is_empty() {
            self.confirm_delete = true;
        }
    }

    fn start_selected_run(&self) -> AppAction {
        if self.selection.iter().any(|selected| *selected) {
            AppAction::StartRun
        } else {
            AppAction::None
        }
    }

    fn handle_form_key(&mut self, key: KeyEvent) -> AppAction {
        match key.code {
            KeyCode::Esc => {
                self.form = None;
                AppAction::None
            }
            KeyCode::Tab | KeyCode::BackTab => {
                self.cycle_form_field(key.code);
                AppAction::None
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.edit_active_field(String::clear);
                AppAction::None
            }
            KeyCode::Backspace => {
                self.edit_active_field(|value| {
                    value.pop();
                });
                AppAction::None
            }
            KeyCode::Enter => self.submit_form(),
            KeyCode::Char(character)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.edit_active_field(|value| value.push(character));
                AppAction::None
            }
            _ => AppAction::None,
        }
    }

    fn cycle_form_field(&mut self, code: KeyCode) {
        if let Some(form) = &mut self.form {
            if code == KeyCode::Tab {
                form.active_field = (form.active_field + 1) % 3;
            } else {
                form.active_field = (form.active_field + 2) % 3;
            }
        }
    }

    fn edit_active_field(&mut self, edit: impl FnOnce(&mut String)) {
        if let Some(form) = &mut self.form {
            edit(form.active_value_mut());
            form.error = None;
        }
    }

    fn submit_form(&mut self) -> AppAction {
        let Some(form) = self.form.take() else {
            return AppAction::None;
        };
        let provider = Provider {
            name: form.name.trim().into(),
            base_url: form.base_url.trim().into(),
            api_key: form.api_key.clone(),
        };
        if let Err(error) = provider.validate() {
            self.form = Some(ProviderForm {
                error: Some(error.to_string()),
                ..form
            });
            return AppAction::None;
        }
        if self.providers.iter().enumerate().any(|(index, existing)| {
            Some(index) != form.editing && existing.name.trim() == provider.name.as_str()
        }) {
            self.form = Some(ProviderForm {
                error: Some("provider name must be unique".into()),
                ..form
            });
            return AppAction::None;
        }
        if let Some(index) = form.editing {
            self.providers[index] = provider;
        } else {
            self.providers.push(provider);
            self.selection.push(true);
            self.provider_cursor = self.providers.len() - 1;
        }
        AppAction::SaveConfig
    }

    fn handle_delete_key(&mut self, code: KeyCode) -> AppAction {
        match code {
            KeyCode::Char('y') => {
                if self.provider_cursor < self.providers.len() {
                    self.providers.remove(self.provider_cursor);
                    self.selection.remove(self.provider_cursor);
                }
                self.confirm_delete = false;
                self.provider_cursor = self
                    .provider_cursor
                    .min(self.providers.len().saturating_sub(1));
                AppAction::SaveConfig
            }
            KeyCode::Char('n') | KeyCode::Esc => {
                self.confirm_delete = false;
                AppAction::None
            }
            _ => AppAction::None,
        }
    }

    fn handle_result_key(&mut self, key: KeyEvent) -> AppAction {
        match key.code {
            KeyCode::Up | KeyCode::Down => {
                self.move_result_cursor(if key.code == KeyCode::Up { -1 } else { 1 });
                AppAction::None
            }
            KeyCode::PageUp | KeyCode::PageDown if self.screen == Screen::Summary => {
                self.scroll_results(key.code);
                AppAction::None
            }
            KeyCode::Enter => {
                self.open_result_details();
                AppAction::None
            }
            KeyCode::Esc => self.leave_results(),
            KeyCode::Char('r') => self.repeat_run(),
            _ => AppAction::None,
        }
    }

    fn open_result_details(&mut self) {
        if self.result_cursor < self.results.len() {
            self.change_screen(Screen::Details(self.result_cursor));
        }
    }

    fn leave_results(&mut self) -> AppAction {
        let was_running = self.screen == Screen::Running;
        self.change_screen(Screen::Providers);
        if was_running {
            AppAction::CancelRun
        } else {
            AppAction::None
        }
    }

    fn repeat_run(&self) -> AppAction {
        if self.screen == Screen::Summary && self.selection.iter().any(|selected| *selected) {
            AppAction::StartRun
        } else {
            AppAction::None
        }
    }

    fn handle_details_key(&mut self, key: KeyEvent) -> AppAction {
        match key.code {
            KeyCode::Up | KeyCode::Down => {
                self.move_result_cursor(if key.code == KeyCode::Up { -1 } else { 1 });
                self.change_screen(Screen::Details(self.result_cursor));
                AppAction::None
            }
            KeyCode::PageUp | KeyCode::PageDown => {
                self.scroll_results(key.code);
                AppAction::None
            }
            KeyCode::Enter | KeyCode::Esc => {
                let screen = if self.discovery_remaining == 0
                    && !self.results.is_empty()
                    && self.results.iter().all(ResultEntry::is_terminal)
                {
                    Screen::Summary
                } else {
                    Screen::Running
                };
                self.change_screen(screen);
                AppAction::None
            }
            _ => AppAction::None,
        }
    }

    fn change_screen(&mut self, screen: Screen) {
        if self.screen != screen {
            self.screen = screen;
            self.scroll_offset = 0;
        }
    }

    fn scroll_results(&mut self, code: KeyCode) {
        self.scroll_offset = if code == KeyCode::PageUp {
            self.scroll_offset.saturating_sub(1)
        } else {
            self.scroll_offset.saturating_add(1)
        };
    }

    fn move_result_cursor(&mut self, direction: isize) {
        let next = if matches!(self.screen, Screen::Summary | Screen::Details(_)) {
            let order = crate::summary::ordered_model_indices(&self.results);
            if order.is_empty() {
                0
            } else {
                let position = order
                    .iter()
                    .position(|index| *index == self.result_cursor)
                    .unwrap_or(0);
                let next_position = if direction < 0 {
                    position.saturating_sub(1)
                } else {
                    (position + 1).min(order.len() - 1)
                };
                order[next_position]
            }
        } else if self.results.is_empty() {
            0
        } else if direction < 0 {
            self.result_cursor.saturating_sub(1)
        } else {
            (self.result_cursor + 1).min(self.results.len() - 1)
        };
        if next != self.result_cursor {
            self.result_cursor = next;
            self.scroll_offset = 0;
        }
    }

    pub fn start_run(&mut self, tx: mpsc::UnboundedSender<ApiEvent>) {
        self.cancel_tasks();
        self.run_generation = self
            .run_generation
            .checked_add(1)
            .expect("run generation exhausted");
        let generation = self.run_generation;
        self.results.clear();
        self.result_cursor = 0;
        self.scroll_offset = 0;
        self.run_started_at = Some(Instant::now());
        self.change_screen(Screen::Running);
        self.form = None;
        self.confirm_delete = false;
        self.discovery = self
            .providers
            .iter()
            .enumerate()
            .map(|(index, _)| {
                if self.is_selected(index) {
                    None
                } else {
                    Some(Ok(Vec::new()))
                }
            })
            .collect();
        self.discovery_remaining = self.selection.iter().filter(|selected| **selected).count();
        self.api_tx = Some(tx.clone());
        if self.discovery_remaining == 0 {
            self.change_screen(Screen::Summary);
            return;
        }

        let providers: Vec<Provider> = self.selected_providers().cloned().collect();
        match build_client(self.options.timeout) {
            Ok(client) => self.client = Some(client),
            Err(error) => {
                for provider in &providers {
                    let _ = tx.send(ApiEvent::ModelsLoaded {
                        generation,
                        provider: provider.name.clone(),
                        result: Err(error.clone()),
                    });
                }
                return;
            }
        }

        for provider in providers {
            let client = self.client.as_ref().unwrap().clone();
            let filters = self.options.filters.clone();
            let tx = tx.clone();
            self.tasks.push(tokio::spawn(async move {
                let result = fetch_models(&client, &provider, &filters).await;
                let _ = tx.send(ApiEvent::ModelsLoaded {
                    generation,
                    provider: provider.name,
                    result,
                });
            }));
        }
    }

    fn selected_providers(&self) -> impl Iterator<Item = &Provider> {
        self.providers
            .iter()
            .enumerate()
            .filter(|(index, _)| self.is_selected(*index))
            .map(|(_, provider)| provider)
    }

    pub fn apply_api_event(&mut self, event: ApiEvent) {
        if event.generation() != self.run_generation {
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
        self.finish_if_ready();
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
            self.finish_if_ready();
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
        let semaphore = Arc::new(Semaphore::new(self.options.concurrency.max(1)));
        let generation = self.run_generation;
        for (provider_index, model) in queue {
            let provider = self.providers[provider_index].clone();
            let client = client.clone();
            let semaphore = semaphore.clone();
            let tx = tx.clone();
            let options = CheckOptions {
                prompt: self.options.prompt.clone(),
                max_tokens: self.options.max_tokens,
            };
            self.tasks.push(tokio::spawn(async move {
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

    fn finish_if_ready(&mut self) {
        if self.discovery_remaining == 0 && self.results.iter().all(ResultEntry::is_terminal) {
            self.change_screen(Screen::Summary);
        }
    }

    pub fn cancel_tasks(&mut self) {
        self.run_generation = self
            .run_generation
            .checked_add(1)
            .expect("run generation exhausted");
        for task in self.tasks.drain(..) {
            task.abort();
        }
        self.api_tx = None;
        self.client = None;
        self.discovery.clear();
        self.discovery_remaining = 0;
    }

    pub async fn run_terminal(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    ) -> io::Result<()> {
        let (tx, rx) = mpsc::unbounded_channel();
        self.run_terminal_events(terminal, EventStream::new(), tx, rx)
            .await
    }

    async fn run_terminal_events<B, S>(
        &mut self,
        terminal: &mut Terminal<B>,
        mut events: S,
        tx: mpsc::UnboundedSender<ApiEvent>,
        mut rx: mpsc::UnboundedReceiver<ApiEvent>,
    ) -> io::Result<()>
    where
        B: ratatui::backend::Backend,
        S: Stream<Item = io::Result<Event>> + Unpin,
        B::Error: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        let mut interval = tokio::time::interval(Duration::from_millis(100));
        terminal
            .draw(|frame| crate::ui::render(frame, self))
            .map_err(io::Error::other)?;
        loop {
            let action = tokio::select! {
                event = events.next() => self.terminal_event_action(event)?,
                event = rx.recv() => {
                    self.apply_terminal_api_event(event);
                    Some(AppAction::None)
                }
                _ = interval.tick() => Some(AppAction::None),
            };
            if self.perform_terminal_action(action, &tx)? {
                return Ok(());
            }
            terminal
                .draw(|frame| crate::ui::render(frame, self))
                .map_err(io::Error::other)?;
        }
    }

    fn terminal_event_action(
        &mut self,
        event: Option<io::Result<Event>>,
    ) -> io::Result<Option<AppAction>> {
        match event {
            Some(Ok(Event::Key(key))) => Ok(Some(self.handle_key(key))),
            Some(Ok(_)) => Ok(Some(AppAction::None)),
            Some(Err(error)) => Err(error),
            None => Ok(None),
        }
    }

    fn apply_terminal_api_event(&mut self, event: Option<ApiEvent>) {
        if let Some(event) = event {
            self.apply_api_event(event);
        }
    }

    fn perform_terminal_action(
        &mut self,
        action: Option<AppAction>,
        tx: &mpsc::UnboundedSender<ApiEvent>,
    ) -> io::Result<bool> {
        match action {
            None => Ok(true),
            Some(AppAction::Quit) => {
                self.cancel_tasks();
                Ok(true)
            }
            Some(AppAction::CancelRun) => {
                self.cancel_tasks();
                Ok(false)
            }
            Some(AppAction::StartRun) => {
                self.start_run(tx.clone());
                Ok(false)
            }
            Some(AppAction::SaveConfig) => {
                save_store(&self.config_path, &self.providers).map_err(io::Error::other)?;
                Ok(false)
            }
            Some(AppAction::None) => Ok(false),
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::load_store;
    use futures_util::stream;
    use ratatui::backend::TestBackend;

    fn empty_app() -> App {
        App::new(
            Vec::new(),
            PathBuf::from("unused.json"),
            RunOptions::default(),
        )
    }

    fn test_terminal() -> Terminal<TestBackend> {
        Terminal::new(TestBackend::new(80, 30)).unwrap()
    }

    #[test]
    fn terminal_events_preserve_key_error_and_eof_behavior() {
        let mut app = empty_app();
        let quit = app
            .terminal_event_action(Some(Ok(Event::Key(KeyEvent::new(
                KeyCode::Char('q'),
                KeyModifiers::NONE,
            )))))
            .unwrap();
        assert_eq!(quit, Some(AppAction::Quit));
        assert_eq!(
            app.terminal_event_action(Some(Ok(Event::Resize(80, 24))))
                .unwrap(),
            Some(AppAction::None)
        );
        assert!(
            app.terminal_event_action(Some(Err(io::Error::other("input failed"))))
                .is_err()
        );
        assert_eq!(app.terminal_event_action(None).unwrap(), None);
    }

    #[test]
    fn terminal_actions_control_loop_and_empty_run() {
        let mut app = empty_app();
        let (tx, _rx) = mpsc::unbounded_channel();
        assert!(app.perform_terminal_action(None, &tx).unwrap());
        assert!(
            !app.perform_terminal_action(Some(AppAction::None), &tx)
                .unwrap()
        );
        assert!(
            !app.perform_terminal_action(Some(AppAction::CancelRun), &tx)
                .unwrap()
        );
        assert!(
            !app.perform_terminal_action(Some(AppAction::StartRun), &tx)
                .unwrap()
        );
        assert_eq!(app.screen, Screen::Summary);
        assert!(
            app.perform_terminal_action(Some(AppAction::Quit), &tx)
                .unwrap()
        );
    }

    #[test]
    fn terminal_save_persists_valid_providers_and_propagates_validation_errors() {
        let path = std::env::temp_dir().join(format!(
            "provider-tui-{}-terminal-action.json",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let provider = Provider {
            name: "local".into(),
            base_url: "http://127.0.0.1:8080/v1".into(),
            api_key: "test-only-key".into(),
        };
        let mut app = App::new(vec![provider.clone()], path.clone(), RunOptions::default());
        let (tx, _rx) = mpsc::unbounded_channel();
        assert!(
            !app.perform_terminal_action(Some(AppAction::SaveConfig), &tx)
                .unwrap()
        );
        assert_eq!(load_store(&path).unwrap(), vec![provider]);
        app.providers[0].api_key = "invalid key".into();
        assert!(
            app.perform_terminal_action(Some(AppAction::SaveConfig), &tx)
                .is_err()
        );
        std::fs::remove_file(path).unwrap();
    }

    #[tokio::test]
    async fn terminal_loop_renders_and_exits_on_keyboard_quit() {
        let mut app = empty_app();
        let mut terminal = test_terminal();
        let (tx, rx) = mpsc::unbounded_channel();
        let events = stream::iter(vec![Ok(Event::Key(KeyEvent::new(
            KeyCode::Char('q'),
            KeyModifiers::NONE,
        )))]);
        app.run_terminal_events(&mut terminal, events, tx, rx)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn terminal_loop_handles_eof_and_input_errors() {
        let mut app = empty_app();
        let mut terminal = test_terminal();
        let (tx, rx) = mpsc::unbounded_channel();
        let events = stream::iter(Vec::<io::Result<Event>>::new());
        app.run_terminal_events(&mut terminal, events, tx, rx)
            .await
            .unwrap();

        let mut terminal = test_terminal();
        let (tx, rx) = mpsc::unbounded_channel();
        let events = stream::iter(vec![Err(io::Error::other("input failed"))]);
        assert!(
            app.run_terminal_events(&mut terminal, events, tx, rx)
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn terminal_loop_applies_api_events_and_redraws_on_ticks() {
        let mut app = empty_app();
        app.results
            .push(ResultEntry::new("local".into(), "model".into()));
        let mut terminal = test_terminal();
        let (tx, rx) = mpsc::unbounded_channel();
        tx.send(ApiEvent::ModelFinished {
            generation: 0,
            provider: "local".into(),
            model: "model".into(),
            result: Ok(ModelMetrics::default()),
        })
        .unwrap();
        let events = stream::iter(vec![Ok(Event::Resize(80, 30))]).chain(stream::pending());
        let result = tokio::time::timeout(
            Duration::from_millis(150),
            app.run_terminal_events(&mut terminal, events, tx, rx),
        )
        .await;
        assert!(result.is_err());
        assert_eq!(app.results[0].status, RunStatus::Done);
        assert_eq!(app.screen, Screen::Summary);
    }
}
