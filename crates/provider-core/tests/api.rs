mod common;
use common::{MockServer, provider};
use provider_core::api::{ApiError, build_client, fetch_models};
use std::time::Duration;

const ERROR_BODY_LIMIT: usize = 16 * 1024;

async fn discover(server: &MockServer, filters: &[String]) -> Result<Vec<String>, ApiError> {
    fetch_models(
        &build_client(Duration::from_secs(2)).unwrap(),
        &provider(server.address()),
        filters,
    )
    .await
}

async fn assert_http_error(status_line: &str, body: &str, expected: ApiError) -> ApiError {
    let server = MockServer::start(vec![status_line, "application/json", body]);
    let error = discover(&server, &[]).await.unwrap_err();
    assert_eq!(error, expected);
    server.finish();
    error
}

fn capped_error_body() -> String {
    let json = "{\"error\":{\"code\":\"capped\",\"message\":\"bounded\"}}";
    let mut body = " ".repeat(ERROR_BODY_LIMIT - json.len());
    body.push_str(json);
    body
}

fn assert_capped(error: ApiError) {
    assert_eq!(
        error,
        ApiError::Http {
            status: 400,
            code: Some("capped".into()),
            message: "bounded".into(),
        }
    );
}

async fn assert_raw_error_response(response: String) {
    let server = MockServer::start_raw(vec![response]);
    assert_capped(discover(&server, &[]).await.unwrap_err());
    server.finish();
}

#[tokio::test]
async fn invalid_api_key_is_actionable_and_keeps_its_code() {
    let server = MockServer::start(vec![
        "HTTP/1.1 401 Unauthorized",
        "application/json",
        "{\"error\":{\"code\":\"invalid_api_key\",\"message\":\"API-ключ недействителен.\"}}",
    ]);
    let error = discover(&server, &[]).await.unwrap_err();
    assert_eq!(error.code(), Some("invalid_api_key"));
    assert_eq!(
        error.to_string(),
        "API-ключ недействителен. Отредактируйте провайдера."
    );
    server.finish();
}

#[tokio::test]
async fn http_errors_redact_credentials() {
    let cases = [
        (
            "HTTP/1.1 400 Bad Request",
            "{\"error\":{\"code\":\"test-only-key\",\"message\":\"server echoed test-only-key\"}}",
            ApiError::Http {
                status: 400,
                code: Some("[REDACTED]".into()),
                message: "server echoed [REDACTED]".into(),
            },
        ),
        (
            "HTTP/1.1 401 Unauthorized",
            "{\"error\":{\"code\":\"unauthorized\",\"message\":\"received Authorization: Bearer fake-bearer-secret\"}}",
            ApiError::Http {
                status: 401,
                code: Some("unauthorized".into()),
                message: "received Authorization: Bearer [REDACTED]".into(),
            },
        ),
        (
            "HTTP/1.1 401 Unauthorized",
            "{\"error\":{\"code\":\"unauthorized\",\"message\":\"received Authorization: fake-authorization-secret\"}}",
            ApiError::Http {
                status: 401,
                code: Some("unauthorized".into()),
                message: "received Authorization: [REDACTED]".into(),
            },
        ),
        (
            "HTTP/1.1 401 Unauthorized",
            "{\"error\":{\"code\":\"unauthorized\",\"message\":\"received Bearer  fake-bearer-secret\"}}",
            ApiError::Http {
                status: 401,
                code: Some("unauthorized".into()),
                message: "received Bearer  [REDACTED]".into(),
            },
        ),
    ];
    for (status_line, body, expected) in cases {
        assert_http_error(status_line, body, expected).await;
    }
}

#[test]
fn display_formats_remaining_error_variants() {
    let cases = [
        (
            ApiError::Http {
                status: 503,
                code: None,
                message: "unavailable".into(),
            },
            "HTTP 503: unavailable",
        ),
        (ApiError::Timeout, "запрос превысил таймаут"),
        (
            ApiError::Connection("offline".into()),
            "ошибка соединения: offline",
        ),
        (
            ApiError::Tls("bad certificate".into()),
            "ошибка TLS-соединения: bad certificate",
        ),
        (
            ApiError::InvalidResponse("bad json".into()),
            "некорректный ответ: bad json",
        ),
        (
            ApiError::EmptyStream,
            "поток завершился без содержимого и usage",
        ),
        (
            ApiError::NoTokens,
            "в ответе нет сгенерированных токенов",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(error.to_string(), expected);
    }
    assert_eq!(ApiError::Timeout.code(), None);
}

#[tokio::test]
async fn model_filters_are_case_insensitive() {
    let server = MockServer::start(vec![
        "HTTP/1.1 200 OK",
        "application/json",
        "{\"data\":[{\"id\":\"Kimi-K3\"},{\"id\":\"glm-5\"},{\"id\":\"kimi-mini\"}]}",
    ]);
    let filters = vec!["kimi".into()];
    let models = discover(&server, &filters).await.unwrap();
    assert_eq!(models, vec!["Kimi-K3", "kimi-mini"]);
    server.finish();
}

#[tokio::test]
async fn other_http_errors_keep_status_code_and_server_message() {
    let error = assert_http_error(
        "HTTP/1.1 429 Too Many Requests",
        "{\"error\":{\"code\":\"rate_limit\",\"message\":\"slow down\"}}",
        ApiError::Http {
            status: 429,
            code: Some("rate_limit".into()),
            message: "slow down".into(),
        },
    )
    .await;
    let display = error.to_string();
    assert!(display.contains("429"));
    assert!(display.contains("rate_limit"));
    assert!(display.contains("slow down"));
}

#[tokio::test]
async fn invalid_model_json_is_an_invalid_response() {
    let server = MockServer::start(vec!["HTTP/1.1 200 OK", "application/json", "not json"]);
    let error = discover(&server, &[]).await.unwrap_err();
    assert!(matches!(error, ApiError::InvalidResponse(_)));
    server.finish();
}

#[tokio::test]
async fn error_body_bytes_beyond_the_limit_do_not_corrupt_the_envelope() {
    let body = capped_error_body() + "x";
    let split = ERROR_BODY_LIMIT - 10;
    let mut response = "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n".to_string();
    for chunk in [&body[..split], &body[split..]] {
        response.push_str(&format!("{:X}\r\n{}\r\n", chunk.len(), chunk));
    }
    response.push_str("0\r\n\r\n");
    assert_raw_error_response(response).await;
}

#[tokio::test]
async fn error_body_exactly_at_the_limit_does_not_wait_for_more_bytes() {
    let body = capped_error_body();
    let response = format!(
        "HTTP/1.1 400 Bad Request\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        body.len() + 1,
        body
    );
    assert_raw_error_response(response).await;
}
