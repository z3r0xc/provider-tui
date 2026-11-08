use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use provider_tui::{
    api::{ApiError, ModelMetrics},
    app::{App, ResultEntry, RunOptions, RunStatus, Screen},
    config::Provider,
    ui::render,
};
use ratatui::{Terminal, backend::TestBackend};
use std::{path::PathBuf, time::Duration};

fn base_app() -> App {
    App::new(
        vec![Provider {
            name: "local".into(),
            base_url: "http://127.0.0.1:8080/v1".into(),
            api_key: "12345678-secret-tail".into(),
        }],
        PathBuf::from("unused.json"),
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
    app.results.push(row);
    app.screen = Screen::Running;
    app
}

fn app_with_error(message: &str) -> App {
    let mut app = base_app();
    let mut row = ResultEntry::new("samp".into(), "—".into());
    row.status = RunStatus::Error;
    row.error = Some(ApiError::InvalidResponse(message.into()));
    app.results.push(row);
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
    assert!(form_text.contains("▶ Name"), "rendered form: {form_text:?}");
    assert!(!form_text.contains("12345678-secret-tail"));

    app.handle_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    let focused_text = render_text(&app, 100, 24);
    assert!(focused_text.contains("▶ Base URL"));
}

#[test]
fn summary_shows_provider_winners_and_overall_top_three() {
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
        app.results.push(row);
    }
    app.screen = Screen::Summary;
    let text = render_text(&app, 100, 24);
    assert!(text.contains("local-fast"));
    assert!(text.contains("local-medium"));
    assert!(text.contains("remote-best"));
    assert!(!text.contains("local-slow"));
    assert!(text.contains("40.0 TPS"));
    assert!(text.contains("30.0 TPS"));
    assert!(text.contains("20.0 TPS"));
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
        "Статус: Error",
        "TTFT: —",
        "Генерация: —",
        "Токены: 0 (reasoning: 0)",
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
fn summary_page_down_reveals_all_winners_and_ranking_at_minimum_size() {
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
            app.results.push(row);
        }
    }
    app.screen = Screen::Summary;
    let text = render_scrolled_text(&mut app, 16);
    assert!(text.contains("Лучшая модель каждого провайдера:"));
    assert!(text.contains("Топ 3 overall:"));
    for index in 0..6 {
        let winner = format!("provider-{index}: best-{index}");
        assert!(text.contains(&winner), "missing provider winner {winner:?}");
    }
    for expected in [
        "1. provider-0 / best-0 — 40.0 TPS",
        "2. provider-1 / best-1 — 39.0 TPS",
        "3. provider-2 / best-2 — 38.0 TPS",
    ] {
        assert!(
            text.contains(expected),
            "missing overall ranking {expected:?}"
        );
    }
}

#[test]
fn result_cursor_remains_visible_beyond_the_viewport() {
    let mut app = base_app();
    for index in 0..20 {
        app.results
            .push(ResultEntry::new("local".into(), format!("model-{index}")));
    }
    app.result_cursor = 19;
    app.screen = Screen::Running;
    let text = render_text(&app, 110, 15);
    assert!(text.contains("model-19"));
    assert!(!text.contains("model-0"));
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
