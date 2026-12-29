use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use provider_core::{
    api::{ApiError, ModelMetrics},
    config::Provider,
    run::{ResultEntry, RunOptions, RunStatus},
    storage::{EncryptedDb, KeyMode},
};
use provider_tui::{app::{App, Screen}, ui::render};
use ratatui::{Terminal, backend::TestBackend};
use std::{path::PathBuf, time::Duration};

fn base_app() -> App {
    App::new(
        vec![Provider {
            name: "local".into(),
            base_url: "http://127.0.0.1:8080/v1".into(),
            api_key: "12345678-secret-tail".into(),
        }],
        EncryptedDb::with_key(&PathBuf::from("unused.db"), [0u8; 32], KeyMode::Keyfile),
        RunOptions::default(),
    )
}

fn app_with_successful_result() -> App {
    let mut app = base_app();
    let mut row = ResultEntry::new("local".into(), "healthy-model".into());
    row.status = RunStatus::Done;
    row.metrics = ModelMetrics {
        ttft: Some(Duration::from_millis(100)),
        generation: Some(Duration::from_secs(3)),
        total: Some(Duration::from_secs(4)),
        tokens: 100,
        ..ModelMetrics::default()
    };
    app.run.results.push(row);
    app.screen = Screen::Running;
    app
}

fn app_with_error(message: &str) -> App {
    let mut app = base_app();
    let mut row = ResultEntry::new("samp".into(), "—".into());
    row.status = RunStatus::Error;
    row.error = Some(ApiError::InvalidResponse(message.into()));
    app.run.results.push(row);
    app.screen = Screen::Details(0);
    app
}

fn render_text(app: &App, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| render(frame, app)).unwrap();
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}

fn assert_rendered_contains(app: &App, width: u16, height: u16, expected: &[&str]) -> String {
    let text = render_text(app, width, height);
    for fragment in expected {
        assert!(
            text.contains(fragment),
            "rendered output missing {fragment:?}"
        );
    }
    text
}

fn render_scrolled_text(app: &mut App, page_downs: u16) -> String {
    let mut text = render_text(app, 60, 12);
    for _ in 0..page_downs {
        app.handle_key(KeyEvent::new(KeyCode::PageDown, KeyModifiers::NONE));
        text.push_str(&render_text(app, 60, 12));
    }
    text
}

#[test]
fn dashboard_shows_metrics_and_never_the_full_key() {
    let app = app_with_successful_result();
    let text = assert_rendered_contains(&app, 110, 32, &["healthy-model", "25.0", "TTFT"]);
    assert!(!text.contains("12345678-secret-tail"));
}

#[test]
fn details_and_dashboard_show_required_text() {
    let cases = [
        (
            app_with_error(
                "API-ключ недействителен. Отредактируйте провайдера. Повторный запрос не изменит отказ сервера.",
            ),
            90,
            24,
            vec![
                "API-ключ недействителен",
                "Повторный запрос не изменит отказ сервера",
            ],
        ),
        (
            app_with_successful_result(),
            120,
            20,
            vec![
                "1 провайдеров",
                "параллельно=3",
                "max_tokens=128",
                "1/1",
                "средний TPS 25.0",
                "local/healthy-model",
            ],
        ),
    ];
    for (app, width, height, expected) in cases {
        assert_rendered_contains(&app, width, height, &expected);
    }
}

#[test]
fn status_words_and_reasoning_header_are_not_truncated() {
    let mut app = base_app();
    for (model, status) in [
        ("waiting-model", RunStatus::Waiting),
        ("running-model", RunStatus::Running),
        ("done-model", RunStatus::Done),
        ("error-model", RunStatus::Error),
    ] {
        let mut row = ResultEntry::new("local".into(), model.into());
        row.status = status;
        app.run.results.push(row);
    }
    let expected = ["Ожидание", "Выполнение", "Готово", "Ошибка", "Рассуждения"];
    app.screen = Screen::Running;
    assert_rendered_contains(&app, 140, 24, &expected);
    app.screen = Screen::Summary;
    assert_rendered_contains(&app, 140, 24, &expected);
}

#[test]
fn tiny_terminal_gets_a_resize_hint() {
    let text = render_text(&app_with_successful_result(), 40, 8);
    assert!(text.contains("Увеличьте окно терминала"));
    assert!(!text.contains("healthy-model"));
}

#[test]
fn provider_and_form_screens_mask_keys_and_show_focus() {
    let mut app = base_app();
    let provider_text = render_text(&app, 100, 24);
    assert!(provider_text.contains("12345678…tail"));
    assert!(!provider_text.contains("12345678-secret-tail"));

    app.handle_key(KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE));
    let form_text = render_text(&app, 100, 24);
    assert!(form_text.contains("12345678…tail"));
    assert!(form_text.contains("▶ Имя"), "rendered form: {form_text:?}");
    assert!(!form_text.contains("12345678-secret-tail"));

    app.handle_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    let focused_text = render_text(&app, 100, 24);
    assert!(focused_text.contains("▶ Base URL"));
}

#[test]
fn summary_contains_every_model_and_provider_statistics() {
    let mut app = base_app();
    for (provider, model, tokens) in [
        ("local", "local-fast", 160),
        ("local", "local-medium", 80),
        ("remote", "remote-best", 120),
        ("local", "local-slow", 40),
    ] {
        let mut row = ResultEntry::new(provider.into(), model.into());
        row.status = RunStatus::Done;
        row.metrics = ModelMetrics {
            total: Some(Duration::from_secs(4)),
            tokens,
            ..ModelMetrics::default()
        };
        app.run.results.push(row);
    }
    let mut broken = ResultEntry::new("local".into(), "broken-model".into());
    broken.status = RunStatus::Error;
    broken.error = Some(ApiError::InvalidResponse("test-only failure".into()));
    app.run.results.push(broken);
    app.screen = Screen::Summary;
    let text = render_text(&app, 120, 32);
    for expected in [
        "local-fast",
        "local-medium",
        "local-slow",
        "remote-best",
        "broken-model",
        "4 моделей",
        "✔ 3",
        "✖ 1",
        "23.3",
        "40.0 TPS",
    ] {
        assert!(text.contains(expected), "missing {expected:?}");
    }
    assert!(!text.contains("Топ 3 overall"));
}

#[test]
fn details_page_down_reveals_every_line_at_minimum_size() {
    let mut app = app_with_error(
        "API-ключ недействителен. Отредактируйте провайдера. Повторный запрос не изменит отказ сервера. Проверьте адрес сервера. Сохраните изменения перед повтором. Это последняя диагностическая строка.",
    );
    let text = render_scrolled_text(&mut app, 20);
    for expected in [
        "Провайдер: samp",
        "Модель: —",
        "Статус: Ошибка",
        "TTFT: —",
        "Генерация: —",
        "Токены: 0 (рассуждения: 0)",
        "TPS: —",
        "Ошибка:",
        "API-ключ недействителен.",
        "Отредактируйте провайдера.",
        "Повторный запрос не изменит отказ сервера.",
        "Проверьте адрес сервера.",
        "Сохраните изменения перед повтором.",
        "Это последняя диагностическая строка.",
    ] {
        assert!(text.contains(expected), "missing details line {expected:?}");
    }
}

#[test]
fn summary_page_down_reveals_every_model_at_minimum_size() {
    let mut app = base_app();
    for index in 0..6_u64 {
        for (kind, tokens) in [("best", (40 - index) * 4), ("slow", 4)] {
            let mut row = ResultEntry::new(format!("provider-{index}"), format!("{kind}-{index}"));
            row.status = RunStatus::Done;
            row.metrics = ModelMetrics {
                total: Some(Duration::from_secs(4)),
                tokens,
                ..ModelMetrics::default()
            };
            app.run.results.push(row);
        }
    }
    app.screen = Screen::Summary;
    let text = render_scrolled_text(&mut app, 16);
    for index in 0..6 {
        for kind in ["best", "slow"] {
            let model = format!("{kind}-{index}");
            assert!(text.contains(&model), "missing model {model:?}");
        }
    }
    assert!(!text.contains("Топ 3 overall"));
}

#[test]
fn summary_last_model_remains_visible_across_provider_headers() {
    let mut app = base_app();
    for index in 0..12 {
        app.run.results.push(ResultEntry::new(
            format!("provider-{}", index / 2),
            format!("model-{index}"),
        ));
    }
    app.result_cursor = 11;
    app.screen = Screen::Summary;
    let text = render_text(&app, 120, 15);
    assert!(text.contains("model-11"));
}

fn assert_result_cursor_remains_visible(screen: Screen, width: u16) {
    let mut app = base_app();
    for index in 0..20 {
        app.run.results
            .push(ResultEntry::new("local".into(), format!("model-{index}")));
    }
    app.result_cursor = 19;
    app.screen = screen;
    let text = render_text(&app, width, 15);
    assert!(text.contains("model-19"));
    assert!(!text.contains("model-0"));
}

#[test]
fn summary_cursor_remains_visible_beyond_the_viewport() {
    assert_result_cursor_remains_visible(Screen::Summary, 120);
}

#[test]
fn result_cursor_remains_visible_beyond_the_viewport() {
    assert_result_cursor_remains_visible(Screen::Running, 110);
}

#[test]
fn provider_cursor_remains_visible_beyond_the_viewport() {
    let mut app = base_app();
    app.providers = (0..20)
        .map(|index| Provider {
            name: format!("provider-{index}"),
            base_url: format!("https://provider-{index}.example/v1"),
            api_key: "test-only-key".into(),
        })
        .collect();
    app.provider_cursor = 19;
    let text = render_text(&app, 110, 15);
    assert!(text.contains("provider-19"));
    assert!(!text.contains("provider-0"));
}
