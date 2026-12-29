use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use provider_core::{
    config::Provider,
    run::{ResultEntry, RunOptions, RunStatus},
    storage::{EncryptedDb, KeyMode},
};
use provider_tui::app::{App, AppAction, Screen};
use std::path::PathBuf;

fn provider() -> Provider {
    Provider {
        name: "samp".into(),
        base_url: "https://api.samp.team/v1".into(),
        api_key: "old-invalid-key".into(),
    }
}

fn app() -> App {
    app_with_providers(1)
}

fn app_with_providers(count: usize) -> App {
    let providers = (0..count)
        .map(|index| {
            let mut provider = provider();
            provider.name = format!("samp{index}");
            provider
        })
        .collect();
    App::new(
        providers,
        EncryptedDb::with_key(&PathBuf::from("unused.db"), [0u8; 32], KeyMode::Keyfile),
        RunOptions::default(),
    )
}

fn press(app: &mut App, code: KeyCode) -> AppAction {
    press_with_modifiers(app, code, KeyModifiers::NONE)
}

fn press_with_modifiers(app: &mut App, code: KeyCode, modifiers: KeyModifiers) -> AppAction {
    app.handle_key(KeyEvent::new(code, modifiers))
}

fn type_text(app: &mut App, text: &str) {
    for character in text.chars() {
        press(app, KeyCode::Char(character));
    }
}

fn focus_api_key(app: &mut App) {
    press(app, KeyCode::Tab);
    press(app, KeyCode::Tab);
}

fn replace_active_field(app: &mut App, value: &str) {
    press_with_modifiers(app, KeyCode::Char('u'), KeyModifiers::CONTROL);
    type_text(app, value);
}

fn set_result_statuses(app: &mut App, statuses: &[RunStatus]) {
    app.run.results = statuses
        .iter()
        .enumerate()
        .map(|(index, status)| {
            let mut row = ResultEntry::new("samp".into(), format!("model{index}"));
            row.status = *status;
            row
        })
        .collect();
}

fn app_with_replacement_key(value: &str) -> App {
    let mut app = app();
    assert_eq!(press(&mut app, KeyCode::Char('e')), AppAction::None);
    focus_api_key(&mut app);
    replace_active_field(&mut app, value);
    app
}

fn assert_form_closed_by(app: &mut App, code: KeyCode, expected: AppAction) {
    assert_eq!(press(app, code), expected);
    assert!(app.form.is_none());
}

fn assert_y_confirms_delete(app: &mut App) {
    assert_eq!(press(app, KeyCode::Char('y')), AppAction::SaveConfig);
    assert_eq!(app.provider_cursor, 0);
    assert!(!app.confirm_delete);
}

fn assert_delete_cancelled(app: &mut App, cancellation: KeyCode) {
    press(app, KeyCode::Char('d'));
    assert!(app.confirm_delete);
    assert_eq!(press(app, cancellation), AppAction::None);
    assert!(!app.confirm_delete);
    assert_eq!(app.providers.len(), 1);
}

#[test]
fn edit_replaces_the_invalid_key_and_requests_save() {
    let mut app = app_with_replacement_key("new-valid-key");
    assert_form_closed_by(&mut app, KeyCode::Enter, AppAction::SaveConfig);
    assert_eq!(app.providers[0].api_key, "new-valid-key");
    assert_eq!(app.screen, Screen::Providers);
}

#[test]
fn selection_and_delete_keep_the_cursor_valid() {
    let mut app = app();
    assert!(app.is_selected(0));
    press(&mut app, KeyCode::Char(' '));
    assert_eq!(press(&mut app, KeyCode::Enter), AppAction::None);
    press(&mut app, KeyCode::Char(' '));
    assert_delete_cancelled(&mut app, KeyCode::Char('n'));
    press(&mut app, KeyCode::Char('d'));
    assert_y_confirms_delete(&mut app);
    assert!(app.providers.is_empty());
}

#[test]
fn provider_form_submissions_validate_and_mutate_as_expected() {
    enum Setup {
        EmptyAdd,
        Add(&'static str),
        Edit(&'static str),
    }

    struct Case {
        name: &'static str,
        initial_providers: usize,
        setup: Setup,
        expected_action: AppAction,
        expected_names: &'static [&'static str],
    }

    let cases = [
        Case {
            name: "empty add",
            initial_providers: 1,
            setup: Setup::EmptyAdd,
            expected_action: AppAction::None,
            expected_names: &["samp0"],
        },
        Case {
            name: "valid add",
            initial_providers: 1,
            setup: Setup::Add("local"),
            expected_action: AppAction::SaveConfig,
            expected_names: &["samp0", "local"],
        },
        Case {
            name: "duplicate add",
            initial_providers: 2,
            setup: Setup::Add(" samp0 "),
            expected_action: AppAction::None,
            expected_names: &["samp0", "samp1"],
        },
        Case {
            name: "duplicate edit",
            initial_providers: 2,
            setup: Setup::Edit(" samp0 "),
            expected_action: AppAction::None,
            expected_names: &["samp0", "samp1"],
        },
    ];

    for case in cases {
        let mut app = app_with_providers(case.initial_providers);
        match case.setup {
            Setup::EmptyAdd => {
                press(&mut app, KeyCode::Char('a'));
            }
            Setup::Add(name) => {
                press(&mut app, KeyCode::Char('a'));
                replace_active_field(&mut app, name);
                press(&mut app, KeyCode::Tab);
                replace_active_field(&mut app, "http://127.0.0.1:8080/v1");
                press(&mut app, KeyCode::Tab);
                replace_active_field(&mut app, "test-only-key");
            }
            Setup::Edit(name) => {
                press(&mut app, KeyCode::Down);
                press(&mut app, KeyCode::Char('e'));
                replace_active_field(&mut app, name);
            }
        }

        assert_eq!(
            press(&mut app, KeyCode::Enter),
            case.expected_action,
            "case: {}",
            case.name
        );
        match case.expected_action {
            AppAction::None => {
                assert!(app.form.as_ref().unwrap().error.is_some());
                assert_form_closed_by(&mut app, KeyCode::Esc, AppAction::None);
            }
            AppAction::SaveConfig => {
                assert!(app.form.is_none());
                assert_eq!(app.provider_cursor, 1);
                assert!(app.is_selected(1));
            }
            _ => unreachable!(),
        }
        let names: Vec<&str> = app
            .providers
            .iter()
            .map(|provider| provider.name.as_str())
            .collect();
        assert_eq!(names.as_slice(), case.expected_names, "case: {}", case.name);
    }
}

#[test]
fn ctrl_u_clears_only_the_active_form_field() {
    let mut app = app_with_replacement_key("temporary");
    press(&mut app, KeyCode::Char('u'));
    assert_eq!(app.form.as_ref().unwrap().api_key, "temporaryu");
    assert_eq!(
        press_with_modifiers(&mut app, KeyCode::Char('u'), KeyModifiers::CONTROL),
        AppAction::None
    );
    assert_eq!(app.form.as_ref().unwrap().api_key, "");
    assert_form_closed_by(&mut app, KeyCode::Esc, AppAction::None);
    assert_eq!(app.providers[0].api_key, "old-invalid-key");
}

#[test]
fn ctrl_c_always_quits_and_result_keys_navigate() {
    let mut app = app();
    set_result_statuses(&mut app, &[RunStatus::Waiting, RunStatus::Waiting]);
    app.screen = Screen::Running;
    press(&mut app, KeyCode::Down);
    assert_eq!(app.result_cursor, 1);
    assert_eq!(press(&mut app, KeyCode::Enter), AppAction::None);
    assert_eq!(app.screen, Screen::Details(1));
    press(&mut app, KeyCode::Up);
    assert_eq!(app.screen, Screen::Details(0));
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Running);
    app.run
        .results
        .iter_mut()
        .for_each(|row| row.status = RunStatus::Done);
    app.screen = Screen::Summary;
    assert_eq!(press(&mut app, KeyCode::Char('r')), AppAction::StartRun);
    press(&mut app, KeyCode::Char('a'));
    assert_eq!(
        app.handle_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
        AppAction::Quit
    );
}

#[test]
fn q_quits_from_result_screens_but_not_from_text_forms() {
    let mut app = app();
    set_result_statuses(&mut app, &[RunStatus::Done]);
    for screen in [Screen::Running, Screen::Details(0), Screen::Summary] {
        app.screen = screen;
        assert_eq!(press(&mut app, KeyCode::Char('q')), AppAction::Quit);
    }
    app.screen = Screen::Providers;
    press(&mut app, KeyCode::Char('a'));
    assert_eq!(press(&mut app, KeyCode::Char('q')), AppAction::None);
    assert_eq!(app.form.unwrap().name, "q");
}

#[test]
fn summary_navigation_follows_sorted_flattened_model_order() {
    let mut app = app();
    for (provider, model, tokens) in [
        ("remote", "remote-best", 120),
        ("local", "local-slow", 40),
        ("local", "local-fast", 160),
    ] {
        let mut row = ResultEntry::new(provider.into(), model.into());
        row.status = RunStatus::Done;
        row.metrics = provider_core::api::ModelMetrics {
            total: Some(std::time::Duration::from_secs(4)),
            tokens,
            ..provider_core::api::ModelMetrics::default()
        };
        app.run.results.push(row);
    }
    app.screen = Screen::Summary;
    assert_eq!(
        provider_core::summary::ordered_model_indices(&app.run.results),
        vec![2, 1, 0]
    );
    app.result_cursor = 2;
    press(&mut app, KeyCode::Down);
    assert_eq!(app.result_cursor, 1);
    press(&mut app, KeyCode::Down);
    assert_eq!(app.result_cursor, 0);
    press(&mut app, KeyCode::Up);
    assert_eq!(app.result_cursor, 1);
    press(&mut app, KeyCode::Up);
    assert_eq!(app.result_cursor, 2);
}

#[test]
fn provider_navigation_handles_boundaries_and_empty_lists() {
    let mut app = app_with_providers(3);
    assert!(!app.is_selected(3));
    assert_eq!(press(&mut app, KeyCode::Enter), AppAction::StartRun);
    for (code, expected) in [
        (KeyCode::Down, 1),
        (KeyCode::Down, 2),
        (KeyCode::Down, 2),
        (KeyCode::Up, 1),
        (KeyCode::Up, 0),
        (KeyCode::Up, 0),
    ] {
        assert_eq!(press(&mut app, code), AppAction::None);
        assert_eq!(app.provider_cursor, expected);
    }
    assert_eq!(press(&mut app, KeyCode::Char('q')), AppAction::Quit);

    let mut empty = app_with_providers(0);
    for code in [
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Char(' '),
        KeyCode::Char('e'),
        KeyCode::Char('d'),
        KeyCode::Enter,
        KeyCode::Home,
    ] {
        assert_eq!(press(&mut empty, code), AppAction::None);
    }
    assert_eq!(empty.provider_cursor, 0);
    assert!(!empty.confirm_delete);
    assert!(empty.form.is_none());
    press(&mut empty, KeyCode::Char('a'));
    assert!(empty.form.is_some());
}

#[test]
fn form_fields_cycle_and_editing_shortcuts_are_scoped() {
    let mut app = app();
    press(&mut app, KeyCode::Char('a'));
    for (code, expected) in [
        (KeyCode::Tab, 1),
        (KeyCode::Tab, 2),
        (KeyCode::Tab, 0),
        (KeyCode::BackTab, 2),
        (KeyCode::BackTab, 1),
        (KeyCode::BackTab, 0),
    ] {
        press(&mut app, code);
        assert_eq!(app.form.as_ref().unwrap().active_field, expected);
    }

    press(&mut app, KeyCode::Enter);
    assert!(app.form.as_ref().unwrap().error.is_some());
    type_text(&mut app, "x");
    assert!(app.form.as_ref().unwrap().error.is_none());
    press(&mut app, KeyCode::Backspace);
    assert_eq!(app.form.as_ref().unwrap().name, "");
    assert_eq!(
        press_with_modifiers(&mut app, KeyCode::Char('x'), KeyModifiers::ALT),
        AppAction::None
    );
    assert_eq!(
        press_with_modifiers(&mut app, KeyCode::Char('x'), KeyModifiers::CONTROL),
        AppAction::None
    );
    assert_eq!(app.form.as_ref().unwrap().name, "");
    assert_eq!(press(&mut app, KeyCode::Home), AppAction::None);

    let mut release = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
    release.kind = crossterm::event::KeyEventKind::Release;
    assert_eq!(app.handle_key(release), AppAction::None);
    assert!(app.form.is_some());
}

#[test]
fn delete_supports_escape_and_ignores_an_out_of_range_cursor() {
    let mut app = app();
    assert_delete_cancelled(&mut app, KeyCode::Esc);

    press(&mut app, KeyCode::Char('d'));
    assert_eq!(press(&mut app, KeyCode::Home), AppAction::None);
    assert!(app.confirm_delete);
    app.provider_cursor = app.providers.len();
    assert_y_confirms_delete(&mut app);
    assert_eq!(app.providers.len(), 1);
}

#[test]
fn result_keys_handle_empty_terminal_and_cancel_states() {
    let mut app = app();
    app.screen = Screen::Running;
    for code in [KeyCode::Up, KeyCode::Down, KeyCode::Enter] {
        assert_eq!(press(&mut app, code), AppAction::None);
        assert_eq!(app.result_cursor, 0);
        assert_eq!(app.screen, Screen::Running);
    }
    assert_eq!(press(&mut app, KeyCode::Char('r')), AppAction::None);
    assert_eq!(press(&mut app, KeyCode::Esc), AppAction::CancelRun);
    assert_eq!(app.screen, Screen::Providers);

    set_result_statuses(&mut app, &[RunStatus::Waiting, RunStatus::Waiting]);
    app.screen = Screen::Running;
    press(&mut app, KeyCode::Up);
    assert_eq!(app.result_cursor, 0);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Down);
    assert_eq!(app.result_cursor, 1);
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::Down);
    assert_eq!(app.screen, Screen::Details(1));
    assert_eq!(press(&mut app, KeyCode::Enter), AppAction::None);
    assert_eq!(app.screen, Screen::Running);

    set_result_statuses(&mut app, &[RunStatus::Done, RunStatus::Done]);
    app.result_cursor = 1;
    app.screen = Screen::Details(1);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Summary);
    assert_eq!(press(&mut app, KeyCode::Esc), AppAction::None);
    assert_eq!(app.screen, Screen::Providers);

    press(&mut app, KeyCode::Char(' '));
    app.screen = Screen::Summary;
    assert_eq!(press(&mut app, KeyCode::Char('r')), AppAction::None);
    assert_eq!(press(&mut app, KeyCode::Home), AppAction::None);
}

#[test]
fn details_and_summary_scroll_and_reset_on_navigation() {
    let mut app = app();
    set_result_statuses(&mut app, &[RunStatus::Done, RunStatus::Done]);
    app.screen = Screen::Summary;
    press(&mut app, KeyCode::PageDown);
    press(&mut app, KeyCode::PageDown);
    assert_eq!(app.scroll_offset, 2);
    press(&mut app, KeyCode::PageUp);
    assert_eq!(app.scroll_offset, 1);

    press(&mut app, KeyCode::Down);
    assert_eq!(app.result_cursor, 1);
    assert_eq!(app.scroll_offset, 0);
    press(&mut app, KeyCode::PageDown);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.screen, Screen::Details(1));
    assert_eq!(app.scroll_offset, 0);

    press(&mut app, KeyCode::PageDown);
    assert_eq!(app.scroll_offset, 1);
    press(&mut app, KeyCode::Up);
    assert_eq!(app.screen, Screen::Details(0));
    assert_eq!(app.scroll_offset, 0);
    press(&mut app, KeyCode::PageDown);
    press(&mut app, KeyCode::Home);
    assert_eq!(app.scroll_offset, 1);
    press(&mut app, KeyCode::Up);
    assert_eq!(app.screen, Screen::Details(0));
    assert_eq!(app.scroll_offset, 1);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.screen, Screen::Summary);
    assert_eq!(app.scroll_offset, 0);
    press(&mut app, KeyCode::Esc);
    assert_eq!(app.scroll_offset, 0);
    press(&mut app, KeyCode::PageDown);
    assert_eq!(app.scroll_offset, 0);

    app.screen = Screen::Summary;
    app.scroll_offset = u16::MAX;
    press(&mut app, KeyCode::PageDown);
    assert_eq!(app.scroll_offset, u16::MAX);
    press(&mut app, KeyCode::PageUp);
    assert_eq!(app.scroll_offset, u16::MAX - 1);
    app.scroll_offset = 0;
    press(&mut app, KeyCode::PageUp);
    assert_eq!(app.scroll_offset, 0);

    app.screen = Screen::Running;
    app.scroll_offset = 1;
    press(&mut app, KeyCode::PageDown);
    assert_eq!(app.scroll_offset, 1);
}

#[test]
fn run_options_have_the_specified_defaults() {
    let options = RunOptions::default();
    assert!(options.filters.is_empty());
    assert_eq!(
        options.prompt,
        "Напиши один короткий абзац о будущем искусственного интеллекта."
    );
    assert_eq!(options.max_tokens, 128);
    assert_eq!(options.concurrency, 3);
    assert_eq!(options.timeout, std::time::Duration::from_secs(120));
}
