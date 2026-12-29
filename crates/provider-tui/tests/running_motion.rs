use provider_core::{
    config::Provider,
    run::{ResultEntry, RunOptions, RunStatus},
    storage::{EncryptedDb, KeyMode},
};
use provider_tui::app::{App, Screen};
use ratatui::{Terminal, backend::TestBackend};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

fn running_app(elapsed: Duration) -> App {
    let mut app = App::new(
        vec![Provider {
            name: "local".into(),
            base_url: "http://127.0.0.1:8080/v1".into(),
            api_key: "test-only-key".into(),
        }],
        EncryptedDb::with_key(&PathBuf::from("unused.db"), [0u8; 32], KeyMode::Keyfile),
        RunOptions::default(),
    );
    let mut row = ResultEntry::new("local".into(), "running-model".into());
    row.status = RunStatus::Running;
    app.run.results.push(row);
    app.screen = Screen::Running;
    app.run.started_at = Some(Instant::now() - elapsed);
    app
}

fn render_text(app: &App) -> String {
    let backend = TestBackend::new(110, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| provider_tui::ui::render(frame, app))
        .unwrap();
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect()
}

#[test]
fn running_row_uses_time_based_spinner_frames() {
    for (elapsed, expected) in [(Duration::ZERO, "⠋"), (Duration::from_millis(100), "⠙")] {
        let app = running_app(elapsed);
        let text = render_text(&app);
        assert!(text.contains(expected), "missing spinner frame {expected}");
        assert!(text.contains("running-model"));
    }
}
