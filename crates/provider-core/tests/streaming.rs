mod common;
use common::{MockServer, provider};
use provider_core::api::{
    ApiError, CheckOptions, ModelMetrics, ModelProgress, build_client, test_model,
};
use std::time::Duration;
use tokio::sync::mpsc::UnboundedReceiver;

async fn check_model(
    server: &MockServer,
) -> (
    Result<ModelMetrics, ApiError>,
    UnboundedReceiver<ModelProgress>,
) {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let result = test_model(
        &build_client(Duration::from_secs(2)).unwrap(),
        &provider(server.address()),
        "test-model",
        &CheckOptions {
            prompt: "ping".into(),
            max_tokens: 32,
        },
        &tx,
    )
    .await;
    (result, rx)
}

async fn check_responses(
    responses: Vec<&str>,
) -> (
    Result<ModelMetrics, ApiError>,
    UnboundedReceiver<ModelProgress>,
) {
    let server = MockServer::start(responses);
    let outcome = check_model(&server).await;
    server.finish();
    outcome
}

async fn stream_result(body: &str) -> ModelMetrics {
    let (result, _rx) = check_responses(vec!["HTTP/1.1 200 OK", "text/event-stream", body]).await;
    result.unwrap()
}

async fn fallback_result(plain_body: &str) -> Result<ModelMetrics, ApiError> {
    check_responses(vec![
        "HTTP/1.1 200 OK",
        "text/event-stream",
        "data: [DONE]\n\n",
        "HTTP/1.1 200 OK",
        "application/json",
        plain_body,
    ])
    .await
    .0
}

async fn usage_only_metrics(usage: &str) -> ModelMetrics {
    let body = format!("data: {{\"usage\":{usage}}}\n\ndata: [DONE]\n\n");
    let server = MockServer::start(vec!["HTTP/1.1 200 OK", "text/event-stream", &body]);
    let (result, _rx) = tokio::time::timeout(Duration::from_secs(1), check_model(&server))
        .await
        .expect("usage-only stream must not issue a plain fallback request");
    server.finish();
    result.unwrap()
}

#[tokio::test]
async fn usage_only_tokens_do_not_trigger_plain_fallback() {
    let cases = [
        ("{\"prompt_tokens\":3}", 3, 0),
        ("{\"reasoning_tokens\":5}", 0, 5),
    ];
    for (usage, prompt_tokens, reasoning) in cases {
        let result = usage_only_metrics(usage).await;
        assert_eq!(result.tokens, 0);
        assert_eq!(result.prompt_tokens, prompt_tokens);
        assert_eq!(result.reasoning, reasoning);
        assert!(result.stream);
    }
}

#[test]
fn tps_uses_total_end_to_end_time() {
    let metrics = ModelMetrics {
        total: Some(Duration::from_secs(4)),
        tokens: 100,
        ..ModelMetrics::default()
    };
    assert_eq!(metrics.tps(), Some(25.0));
}

#[tokio::test]
async fn parses_chunked_sse_usage_and_reasoning() {
    let body = "data: {\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}\n\ndata: {\"choices\":[{\"delta\":{\"reasoning_content\":\"think\"}}]}\n\ndata: {\"choices\":[],\"usage\":{\"completion_tokens\":12,\"prompt_tokens\":3,\"completion_tokens_details\":{\"reasoning_tokens\":5}}}\n\ndata: [DONE]\n\n";
    let (result, mut rx) =
        check_responses(vec!["HTTP/1.1 200 OK", "text/event-stream", body]).await;
    let result = result.unwrap();
    assert_eq!(result.tokens, 12);
    assert_eq!(result.reasoning, 5);
    assert_eq!(result.prompt_tokens, 3);
    assert_eq!(result.chunks, 2);
    assert!(result.ttft.is_some());
    assert!(matches!(rx.recv().await, Some(ModelProgress::Started)));
    assert!(matches!(
        rx.recv().await,
        Some(ModelProgress::Chunk { chunks: 1, .. })
    ));
    assert!(matches!(
        rx.recv().await,
        Some(ModelProgress::Chunk { chunks: 2, .. })
    ));
}

#[tokio::test]
async fn empty_stream_falls_back_to_plain_usage() {
    let result = fallback_result(
        "{\"choices\":[{\"message\":{\"content\":\"ok\"}}],\"usage\":{\"completion_tokens\":7,\"prompt_tokens\":2,\"reasoning_tokens\":4}}",
    ).await.unwrap();
    assert_eq!(result.tokens, 7);
    assert_eq!(result.reasoning, 4);
    assert!(!result.stream);
    assert_eq!(result.ttft, result.total);
}

#[tokio::test]
async fn malformed_sse_is_ignored_and_final_line_is_processed() {
    let body = "data: {not-json}\n\ndata: {\"choices\":[],\"usage\":{\"completion_tokens\":9,\"prompt_tokens\":2}}";
    let result = stream_result(body).await;
    assert_eq!(result.tokens, 9);
    assert_eq!(result.prompt_tokens, 2);
}

#[tokio::test]
async fn stream_chunks_estimate_tokens_when_usage_is_absent() {
    let body = "data: {\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}\n\ndata: [DONE]\n\n";
    let result = stream_result(body).await;
    assert_eq!(result.tokens, 1);
    assert_eq!(result.chunks, 1);
    assert!(result.stream);
}

#[tokio::test]
async fn plain_response_without_usage_returns_no_tokens() {
    let error = fallback_result("{\"choices\":[{\"message\":{\"content\":\"ok\"}}]}")
        .await
        .unwrap_err();
    assert_eq!(error, ApiError::NoTokens);
}
