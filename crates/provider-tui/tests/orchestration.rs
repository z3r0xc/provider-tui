mod common;
use common::{MockServer, provider as mock_provider};
use provider_core::{
    api::{ApiError, ModelMetrics},
    config::Provider,
    run::{ApiEvent, ResultEntry, RunOptions, RunStatus, round_robin_models},
    storage::{EncryptedDb, KeyMode},
};
use provider_tui::app::{App, Screen};
use std::{net::SocketAddr, path::PathBuf, time::Duration};

fn provider_for(name: &str, address: SocketAddr) -> Provider {
    let mut provider = mock_provider(address);
    provider.name = name.into();
    provider
}

async fn run_to_summary(app: &mut App) {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    app.start_run(tx);
    while app.screen != Screen::Summary {
        let event = tokio::time::timeout(Duration::from_secs(3), rx.recv())
            .await
            .unwrap()
            .unwrap();
        app.apply_api_event(event);
    }
}

#[tokio::test]
async fn invalid_provider_does_not_cancel_a_healthy_provider() {
    let unauthorized = MockServer::start(vec![
        "HTTP/1.1 401 Unauthorized",
        "application/json",
        "{\"error\":{\"code\":\"invalid_api_key\",\"message\":\"API-ключ недействителен.\"}}",
    ]);
    let healthy = MockServer::start(vec![
        "HTTP/1.1 200 OK",
        "application/json",
        "{\"data\":[{\"id\":\"healthy-model\"}]}",
        "HTTP/1.1 200 OK",
        "text/event-stream",
        "data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\n\ndata: {\"usage\":{\"completion_tokens\":2}}\n\ndata: [DONE]\n\n",
    ]);
    let mut app = App::new(
        vec![
            provider_for("bad", unauthorized.address()),
            provider_for("good", healthy.address()),
        ],
        EncryptedDb::with_key(&PathBuf::from("unused.db"), [0u8; 32], KeyMode::Keyfile),
        RunOptions::default(),
    );
    run_to_summary(&mut app).await;
    assert!(app.run.results.iter().any(|row| {
        row.provider == "bad"
            && row.model == "—"
            && row.status == RunStatus::Error
            && row.error.as_ref().and_then(ApiError::code) == Some("invalid_api_key")
    }));
    assert!(app.run.results.iter().any(|row| {
        row.provider == "good" && row.model == "healthy-model" && row.status == RunStatus::Done
    }));
    unauthorized.finish();
    healthy.finish();
}

#[test]
fn model_queue_alternates_providers_before_repeating_one() {
    let groups = vec![
        vec!["a1".into(), "a2".into()],
        vec!["b1".into(), "b2".into()],
    ];
    let order = round_robin_models(&groups);
    let labels: Vec<&str> = order.iter().map(|(_, model)| model.as_str()).collect();
    assert_eq!(labels, vec!["a1", "b1", "a2", "b2"]);
    assert_eq!(
        order
            .iter()
            .map(|(provider, _)| *provider)
            .collect::<Vec<_>>(),
        vec![0, 1, 0, 1]
    );

    let uneven = vec![
        vec!["a1".into(), "a2".into(), "a3".into()],
        vec![],
        vec!["c1".into()],
    ];
    assert_eq!(
        round_robin_models(&uneven),
        vec![
            (0, "a1".into()),
            (2, "c1".into()),
            (0, "a2".into()),
            (0, "a3".into())
        ]
    );
}

#[tokio::test]
async fn empty_discovery_and_model_failure_both_reach_summary() {
    let empty = MockServer::start(vec!["HTTP/1.1 200 OK", "application/json", "{\"data\":[]}"]);
    let failing = MockServer::start(vec![
        "HTTP/1.1 200 OK",
        "application/json",
        "{\"data\":[{\"id\":\"broken-model\"}]}",
        "HTTP/1.1 500 Internal Server Error",
        "application/json",
        "{\"error\":{\"code\":\"overloaded\",\"message\":\"Try later\"}}",
    ]);
    let mut app = App::new(
        vec![
            provider_for("empty", empty.address()),
            provider_for("broken", failing.address()),
        ],
        EncryptedDb::with_key(&PathBuf::from("unused.db"), [0u8; 32], KeyMode::Keyfile),
        RunOptions::default(),
    );
    run_to_summary(&mut app).await;
    assert!(!app.run.results.iter().any(|row| row.provider == "empty"));
    let row = app
        .run
        .results
        .iter()
        .find(|row| row.provider == "broken")
        .unwrap();
    assert_eq!(row.model, "broken-model");
    assert_eq!(row.status, RunStatus::Error);
    assert_eq!(
        row.error.as_ref().and_then(ApiError::code),
        Some("overloaded")
    );
    empty.finish();
    failing.finish();
}

#[test]
fn events_update_only_the_exact_provider_model_row() {
    let mut app = App::new(
        Vec::new(),
        EncryptedDb::with_key(&PathBuf::from("unused.db"), [0u8; 32], KeyMode::Keyfile),
        RunOptions::default(),
    );
    app.run.results = vec![
        ResultEntry::new("bad".into(), "shared".into()),
        ResultEntry::new("good".into(), "shared".into()),
    ];
    app.apply_api_event(ApiEvent::ModelsLoaded {
        generation: 0,
        provider: "missing".into(),
        result: Ok(Vec::new()),
    });
    assert_eq!(app.run.results.len(), 2);
    app.run.results[1].error = Some(ApiError::Timeout);
    app.apply_api_event(ApiEvent::ModelStarted {
        generation: 0,
        provider: "good".into(),
        model: "shared".into(),
    });
    assert_eq!(app.run.results[0].status, RunStatus::Waiting);
    assert_eq!(app.run.results[1].status, RunStatus::Running);
    assert!(app.run.results[1].started_at.is_some());
    assert!(app.run.results[1].error.is_none());

    app.apply_api_event(ApiEvent::ModelStarted {
        generation: 0,
        provider: "missing".into(),
        model: "shared".into(),
    });
    app.apply_api_event(ApiEvent::ModelChunk {
        generation: 0,
        provider: "missing".into(),
        model: "shared".into(),
        chunks: 99,
        ttft: None,
    });
    app.apply_api_event(ApiEvent::ModelFinished {
        generation: 0,
        provider: "missing".into(),
        model: "shared".into(),
        result: Err(ApiError::Timeout),
    });
    assert_eq!(app.run.results[0].status, RunStatus::Waiting);
    assert_eq!(app.run.results[1].status, RunStatus::Running);

    app.apply_api_event(ApiEvent::ModelChunk {
        generation: 0,
        provider: "good".into(),
        model: "shared".into(),
        chunks: 2,
        ttft: Some(Duration::from_millis(20)),
    });
    assert_eq!(app.run.results[0].metrics.chunks, 0);
    assert_eq!(app.run.results[1].metrics.chunks, 2);
    assert_eq!(app.run.results[1].metrics.ttft, Some(Duration::from_millis(20)));
    assert!(app.run.results[1].last_chunk_at.is_some());

    let metrics = ModelMetrics {
        tokens: 2,
        ..ModelMetrics::default()
    };
    app.apply_api_event(ApiEvent::ModelFinished {
        generation: 0,
        provider: "good".into(),
        model: "shared".into(),
        result: Ok(metrics.clone()),
    });
    assert_eq!(app.run.results[0].status, RunStatus::Waiting);
    assert_eq!(app.run.results[1].status, RunStatus::Done);
    assert_eq!(app.run.results[1].metrics, metrics);
    assert_eq!(app.screen, Screen::Providers);

    app.apply_api_event(ApiEvent::ModelFinished {
        generation: 0,
        provider: "bad".into(),
        model: "shared".into(),
        result: Err(ApiError::Timeout),
    });
    assert_eq!(app.run.results[0].status, RunStatus::Error);
    assert_eq!(app.run.results[0].error, Some(ApiError::Timeout));
    assert_eq!(app.screen, Screen::Summary);
}

#[test]
fn queued_events_after_cancel_cannot_finish_the_run() {
    let mut app = App::new(
        Vec::new(),
        EncryptedDb::with_key(&PathBuf::from("unused.db"), [0u8; 32], KeyMode::Keyfile),
        RunOptions::default(),
    );
    app.run.results
        .push(ResultEntry::new("local".into(), "model".into()));
    app.screen = Screen::Running;
    app.cancel_tasks();

    app.apply_api_event(ApiEvent::ModelFinished {
        generation: 0,
        provider: "local".into(),
        model: "model".into(),
        result: Ok(ModelMetrics::default()),
    });

    assert_eq!(app.run.results[0].status, RunStatus::Waiting);
    assert_eq!(app.screen, Screen::Running);
}

#[tokio::test]
async fn events_from_a_previous_run_cannot_mutate_the_new_run() {
    let mut app = App::new(
        vec![Provider {
            name: "local".into(),
            base_url: "http://127.0.0.1:9/v1".into(),
            api_key: "test-only-key".into(),
        }],
        EncryptedDb::with_key(&PathBuf::from("unused.db"), [0u8; 32], KeyMode::Keyfile),
        RunOptions::default(),
    );
    let stale = ApiEvent::ModelFinished {
        generation: 0,
        provider: "local".into(),
        model: "model".into(),
        result: Ok(ModelMetrics {
            tokens: 99,
            ..ModelMetrics::default()
        }),
    };
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    app.start_run(tx);
    app.run.results = vec![ResultEntry::new("local".into(), "model".into())];

    app.apply_api_event(stale);

    assert_eq!(app.run.results[0].status, RunStatus::Waiting);
    assert_eq!(app.run.results[0].metrics.tokens, 0);
    assert_eq!(app.screen, Screen::Running);
    app.cancel_tasks();
}

#[tokio::test]
async fn no_selected_providers_finishes_without_tasks() {
    let mut app = App::new(
        Vec::new(),
        EncryptedDb::with_key(&PathBuf::from("unused.db"), [0u8; 32], KeyMode::Keyfile),
        RunOptions::default(),
    );
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    app.start_run(tx);
    assert_eq!(app.screen, Screen::Summary);
    assert!(rx.try_recv().is_err());
    app.cancel_tasks();
}
