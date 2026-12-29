use crossterm::event::{Event, EventStream, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use futures_util::{Stream, StreamExt};
use provider_core::{
    config::Provider,
    run::{ApiEvent, RunOptions, RunState},
    storage::EncryptedDb,
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{io, time::Duration};
use tokio::{
    runtime::Handle,
    sync::mpsc,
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

pub struct App {
    pub providers: Vec<Provider>,
    pub provider_cursor: usize,
    pub run: RunState,
    pub screen: Screen,
    pub form: Option<ProviderForm>,
    pub result_cursor: usize,
    pub confirm_delete: bool,
    pub scroll_offset: u16,
    pub options: RunOptions,
    db: EncryptedDb,
    selection: Vec<bool>,
    bridge: Option<JoinHandle<()>>,
}

impl App {
    pub fn new(providers: Vec<Provider>, db: EncryptedDb, options: RunOptions) -> Self {
        let selection = vec![true; providers.len()];
        Self {
            providers,
            provider_cursor: 0,
            run: RunState::new(),
            screen: Screen::Providers,
            form: None,
            result_cursor: 0,
            confirm_delete: false,
            scroll_offset: 0,
            options,
            db,
            selection,
            bridge: None,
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
                error: Some("имя провайдера должно быть уникальным".into()),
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
        if self.result_cursor < self.run.results.len() {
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
                let screen = if self.run.is_finished() && !self.run.results.is_empty() {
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
            let order = provider_core::summary::ordered_model_indices(&self.run.results);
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
        } else if self.run.results.is_empty() {
            0
        } else if direction < 0 {
            self.result_cursor.saturating_sub(1)
        } else {
            (self.result_cursor + 1).min(self.run.results.len() - 1)
        };
        if next != self.result_cursor {
            self.result_cursor = next;
            self.scroll_offset = 0;
        }
    }

    pub fn start_run(&mut self, tx: mpsc::UnboundedSender<ApiEvent>) {
        let providers: Vec<Provider> = self.selected_providers().cloned().collect();
        if providers.is_empty() {
            self.cancel_tasks();
            self.run = RunState::new();
            self.result_cursor = 0;
            self.scroll_offset = 0;
            self.form = None;
            self.confirm_delete = false;
            self.change_screen(Screen::Summary);
            return;
        }
        let Ok(handle) = Handle::try_current() else {
            return;
        };
        self.result_cursor = 0;
        self.scroll_offset = 0;
        self.change_screen(Screen::Running);
        self.form = None;
        self.confirm_delete = false;
        let Some(mut rx) = self.run.start(&handle, &providers, self.options.clone()) else {
            return;
        };
        self.bridge = Some(handle.spawn(async move {
            while let Some(event) = rx.recv().await {
                if tx.send(event).is_err() {
                    break;
                }
            }
        }));
    }

    fn selected_providers(&self) -> impl Iterator<Item = &Provider> {
        self.providers
            .iter()
            .enumerate()
            .filter(|(index, _)| self.is_selected(*index))
            .map(|(_, provider)| provider)
    }

    pub fn apply_api_event(&mut self, event: ApiEvent) {
        self.run.apply(event);
        if self.run.is_finished() && (!self.run.results.is_empty() || self.run.started_at.is_some()) {
            self.change_screen(Screen::Summary);
        }
    }

    pub fn cancel_tasks(&mut self) {
        self.run.cancel();
        if let Some(task) = self.bridge.take() {
            task.abort();
        }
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
                self.db
                    .save_providers(&self.providers)
                    .map_err(io::Error::other)?;
                Ok(false)
            }
            Some(AppAction::None) => Ok(false),
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use provider_core::{
        api::ModelMetrics,
        run::{ResultEntry, RunStatus},
        storage::KeyMode,
    };
    use futures_util::stream;
    use ratatui::backend::TestBackend;
    use std::path::PathBuf;

    fn empty_app() -> App {
        App::new(
            Vec::new(),
            EncryptedDb::with_key(&PathBuf::from("unused.db"), [0u8; 32], KeyMode::Keyfile),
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
            "provider-tui-{}-terminal-action.db",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        let key = [7u8; 32];
        let provider = Provider {
            name: "local".into(),
            base_url: "http://127.0.0.1:8080/v1".into(),
            api_key: "test-only-key".into(),
        };
        let mut app = App::new(
            vec![provider.clone()],
            EncryptedDb::with_key(&path, key, KeyMode::Keyfile),
            RunOptions::default(),
        );
        let (tx, _rx) = mpsc::unbounded_channel();
        assert!(
            !app.perform_terminal_action(Some(AppAction::SaveConfig), &tx)
                .unwrap()
        );
        assert_eq!(
            EncryptedDb::with_key(&path, key, KeyMode::Keyfile)
                .load_providers()
                .unwrap(),
            vec![provider]
        );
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
        app.run
            .results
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
        assert_eq!(app.run.results[0].status, RunStatus::Done);
        assert_eq!(app.screen, Screen::Summary);
    }
}
