mod common;
use common::{MockServer, provider as mock_provider};
use provider_core::{
    api::{ApiError, ModelMetrics},
    config::Provider,
    run::{ApiEvent, ResultEntry, RunOptions, RunState, RunStatus, round_robin_models},
};
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;

fn provider_for(name: &str, address: std::net::SocketAddr) -> Provider {
    let mut provider = mock_provider(address);
    provider.name = name.into();
    provider
}

async fn drive(run: &mut RunState, rx: &mut UnboundedReceiver<ApiEvent>) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
    while !run.is_finished() {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        let event = tokio::time::timeout(remaining, rx.recv())
            .await
            .expect("run timed out")
            .expect("event channel closed");
        run.apply(event);
    }
}

#[test]
fn model_queue_alternates_providers_before_repeating_one() {
    let groups = vec![
        vec!["a1".into(), "a2".into()],
        vec!["b1".into(), "b2".into()],
    ];
    assert_eq!(
        round_robin_models(&groups),
        vec![
            (0, "a1".into()),
            (1, "b1".into()),
            (0, "a2".into()),
            (1, "b2".into())
        ]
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
async fn start_runs_models_and_records_success_and_discovery_error() {
    let healthy = MockServer::start(vec![
        "HTTP/1.1 200 OK",
        "application/json",
        "{\"data\":[{\"id\":\"healthy-model\"}]}",
        "HTTP/1.1 200 OK",
        "text/event-stream",
        "data: {\"choices\":[{\"delta\":{\"content\":\"ok\"}}]}\n\ndata: {\"usage\":{\"completion_tokens\":2}}\n\ndata: [DONE]\n\n",
    ]);
    let unauthorized = MockServer::start(vec![
        "HTTP/1.1 401 Unauthorized",
        "application/json",
        "{\"error\":{\"code\":\"invalid_api_key\",\"message\":\"API-ключ недействителен.\"}}",
    ]);
    let providers = vec![
        provider_for("good", healthy.address()),
        provider_for("bad", unauthorized.address()),
    ];
    let mut run = RunState::new();
    let mut rx = run
        .start(&tokio::runtime::Handle::current(), &providers, RunOptions::default())
        .unwrap();
    drive(&mut run, &mut rx).await;

    assert!(run.is_finished());
    assert_eq!(run.pending(), 0);
    assert!(run.elapsed().is_some());
    assert!(run.results.iter().any(|row| {
        row.provider == "good"
            && row.model == "healthy-model"
            && row.status == RunStatus::Done
            && row.metrics.tokens == 2
    }));
    assert!(run.results.iter().any(|row| {
        row.provider == "bad"
            && row.model == "—"
            && row.status == RunStatus::Error
            && row.error.as_ref().and_then(ApiError::code) == Some("invalid_api_key")
    }));
    healthy.finish();
    unauthorized.finish();
}

#[tokio::test]
async fn empty_start_finishes_without_events() {
    let mut run = RunState::new();
    let mut rx = run
        .start(
            &tokio::runtime::Handle::current(),
            &[],
            RunOptions::default(),
        )
        .unwrap();
    assert!(run.is_finished());
    assert_eq!(run.pending(), 0);
    assert!(run.elapsed().is_some());
    assert!(rx.try_recv().is_err());
}

#[test]
fn pending_and_finished_track_terminal_results() {
    let mut run = RunState::new();
    run.results
        .push(ResultEntry::new("local".into(), "waiting".into()));
    assert!(!run.is_finished());
    assert_eq!(run.pending(), 1);
    run.results[0].status = RunStatus::Done;
    assert!(run.is_finished());
    assert_eq!(run.pending(), 0);
    assert!(run.elapsed().is_none());
}

#[tokio::test]
async fn stale_generation_events_are_ignored_and_cancel_resets_run() {
    let server = MockServer::start(vec![]);
    let providers = vec![provider_for("local", server.address())];
    let mut run = RunState::new();
    let mut rx = run
        .start(
            &tokio::runtime::Handle::current(),
            &providers,
            RunOptions::default(),
        )
        .unwrap();
    run.results
        .push(ResultEntry::new("local".into(), "model".into()));
    run.apply(ApiEvent::ModelFinished {
        generation: 0,
        provider: "local".into(),
        model: "model".into(),
        result: Ok(ModelMetrics::default()),
    });
    assert_eq!(run.results[0].status, RunStatus::Waiting);

    run.cancel();
    assert!(run.started_at.is_none());
    assert!(run.elapsed().is_none());
    while let Ok(event) = rx.try_recv() {
        run.apply(event);
    }
    run.apply(ApiEvent::ModelFinished {
        generation: 1,
        provider: "local".into(),
        model: "model".into(),
        result: Ok(ModelMetrics::default()),
    });
    assert_eq!(run.results[0].status, RunStatus::Waiting);
    server.finish();
}
