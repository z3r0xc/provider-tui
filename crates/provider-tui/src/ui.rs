use crate::app::{App, ProviderForm, Screen};
use provider_core::{
    config::Provider,
    run::{ResultEntry, RunStatus},
};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Cell, Clear, Paragraph, Row, Table, Wrap},
};
use std::{cmp::Ordering, time::Duration};

pub fn render(frame: &mut Frame, app: &App) {
    let area = frame.area();
    if area.width < 60 || area.height < 12 {
        let rows = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(1),
            Constraint::Fill(1),
        ])
        .split(area);
        frame.render_widget(
            Paragraph::new("Увеличьте окно терминала").alignment(Alignment::Center),
            rows[1],
        );
        return;
    }

    match &app.screen {
        Screen::Providers => render_providers(frame, app, area),
        Screen::Running | Screen::Details(_) => render_results(frame, app, area),
        Screen::Summary => crate::summary::render_summary(frame, app, area, |entry, max_tps| {
            result_row(entry, max_tps, None)
        }),
    }
}

fn render_results(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let rows = Layout::vertical([
        Constraint::Length(4),
        Constraint::Min(5),
        Constraint::Length(2),
    ])
    .split(area);
    render_header(frame, app, rows[0]);

    let elapsed = app
        .run
        .started_at
        .map_or(Duration::ZERO, |start| start.elapsed());
    let reduced_motion =
        std::env::var_os("PROVIDER_TUI_REDUCED_MOTION").is_some_and(|value| value == "1");
    let running_frame = crate::motion::frame(elapsed, reduced_motion);

    let max_tps = app
        .run
        .results
        .iter()
        .filter_map(|entry| entry.metrics.tps())
        .fold(0.0_f64, f64::max);
    let selected = match &app.screen {
        Screen::Details(index) => Some(*index),
        _ => Some(app.result_cursor),
    };
    let visible = rows[1].height.saturating_sub(3).max(1) as usize;
    let offset = selected
        .unwrap_or(0)
        .saturating_sub(visible.saturating_sub(1));
    let table_rows = app
        .run
        .results
        .iter()
        .enumerate()
        .skip(offset)
        .take(visible)
        .map(|(index, entry)| {
            let animation = matches!(entry.status, RunStatus::Running).then_some(running_frame);
            let mut row = result_row(entry, max_tps, animation);
            if selected == Some(index) {
                row = row.style(Style::default().bg(Color::DarkGray));
            }
            row
        });
    let header = Row::new([
        "Провайдер",
        "Модель",
        "Статус",
        "TTFT",
        "Генерация",
        "Токены",
        "Рассуждения",
        "TPS",
        "Скорость",
    ])
    .style(Style::default().add_modifier(Modifier::BOLD));
    let table = Table::new(
        table_rows,
        [
            Constraint::Length(14),
            Constraint::Min(16),
            Constraint::Length(15),
            Constraint::Length(9),
            Constraint::Length(11),
            Constraint::Length(9),
            Constraint::Length(13),
            Constraint::Length(8),
            Constraint::Length(14),
        ],
    )
    .header(header)
    .block(Block::bordered().title("Модели"));
    frame.render_widget(table, rows[1]);

    let keys = match &app.screen {
        Screen::Details(_) => "Esc — назад   q — выход",
        _ => "↑/↓ — выбор   Enter — подробнее   Esc — провайдеры   q — выход",
    };
    let footer = vec![Line::from(progress_line(app)), Line::from(keys)];
    frame.render_widget(Paragraph::new(footer), rows[2]);

    if let Screen::Details(index) = &app.screen {
        frame.render_widget(Clear, rows[1]);
        render_details(frame, app, *index, rows[1]);
    }
}

fn render_header(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let (mut waiting, mut running, mut done, mut errors) = (0, 0, 0, 0);
    for entry in &app.run.results {
        match &entry.status {
            RunStatus::Waiting => waiting += 1,
            RunStatus::Running => running += 1,
            RunStatus::Done => done += 1,
            RunStatus::Error => errors += 1,
        }
    }
    let selected_providers = app
        .providers
        .iter()
        .enumerate()
        .filter(|(index, _)| app.is_selected(*index))
        .count();
    let elapsed = app
        .run
        .started_at
        .map(|started| started.elapsed().as_secs())
        .unwrap_or(0);
    let lines = vec![
        Line::from(format!(
            "{selected_providers} провайдеров · {} моделей · ⏳ {waiting} · ● {running} · ✔ {done} · ✖ {errors}",
            app.run.results.len()
        )),
        Line::from(format!(
            "параллельно={} · max_tokens={} · прошло={elapsed}s",
            app.options.concurrency, app.options.max_tokens
        )),
    ];
    frame.render_widget(
        Paragraph::new(lines).block(Block::bordered().title("Проверка провайдеров")),
        area,
    );
}

fn progress_line(app: &App) -> String {
    let finished = app
        .run
        .results
        .iter()
        .filter(|entry| matches!(entry.status, RunStatus::Done | RunStatus::Error))
        .count();
    let errors = app
        .run
        .results
        .iter()
        .filter(|entry| entry.status == RunStatus::Error)
        .count();
    let mut line = format!("{finished}/{} · ошибок {errors}", app.run.results.len());
    let successful: Vec<&ResultEntry> = app
        .run
        .results
        .iter()
        .filter(|entry| entry.status == RunStatus::Done)
        .collect();
    let tps_values: Vec<f64> = successful
        .iter()
        .filter_map(|entry| entry.metrics.tps())
        .collect();
    if !tps_values.is_empty() {
        let average = tps_values.iter().sum::<f64>() / tps_values.len() as f64;
        line.push_str(&format!(" · средний TPS {average:.1}"));
        if let Some(leader) = successful.iter().max_by(|left, right| {
            left.metrics
                .tps()
                .unwrap_or(0.0)
                .partial_cmp(&right.metrics.tps().unwrap_or(0.0))
                .unwrap_or(Ordering::Equal)
        }) {
            line.push_str(&format!(
                " · 🏆 {}/{} ({:.1} t/s)",
                leader.provider,
                leader.model,
                leader.metrics.tps().unwrap_or(0.0)
            ));
        }
    }
    line
}

pub(crate) fn result_row<'a>(
    entry: &'a ResultEntry,
    max_tps: f64,
    running_frame: Option<&str>,
) -> Row<'a> {
    let (icon, label, color) = match &entry.status {
        RunStatus::Waiting => ("⏳", status_label(RunStatus::Waiting), Color::Yellow),
        RunStatus::Running => (running_frame.unwrap_or("●"), status_label(RunStatus::Running), Color::Cyan),
        RunStatus::Done => ("✔", status_label(RunStatus::Done), Color::Green),
        RunStatus::Error => ("✖", status_label(RunStatus::Error), Color::Red),
    };
    let tps = entry.metrics.tps();
    Row::new([
        Cell::from(entry.provider.as_str()),
        Cell::from(entry.model.as_str()),
        Cell::from(format!("{icon} {label}")).style(Style::default().fg(color)),
        Cell::from(format_duration(entry.metrics.ttft)),
        Cell::from(format_duration(entry.metrics.generation)),
        Cell::from(entry.metrics.tokens.to_string()),
        Cell::from(entry.metrics.reasoning.to_string()),
        Cell::from(tps.map_or_else(|| "—".into(), |value| format!("{value:.1}"))),
        Cell::from(speed_bar(tps, max_tps)),
    ])
}

fn status_label(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Waiting => "Ожидание",
        RunStatus::Running => "Выполнение",
        RunStatus::Done => "Готово",
        RunStatus::Error => "Ошибка",
    }
}

fn format_duration(duration: Option<Duration>) -> String {
    match duration {
        Some(value) if value < Duration::from_secs(1) => format!("{} ms", value.as_millis()),
        Some(value) => format!("{:.2} s", value.as_secs_f64()),
        None => "—".into(),
    }
}

fn speed_bar(tps: Option<f64>, max_tps: f64) -> String {
    let filled = match tps {
        Some(value) if max_tps > 0.0 => ((value / max_tps) * 14.0).round() as usize,
        _ => 0,
    }
    .min(14);
    format!("{}{}", "█".repeat(filled), "░".repeat(14 - filled))
}

fn render_details(frame: &mut Frame, app: &App, index: usize, area: ratatui::layout::Rect) {
    let Some(entry) = app.run.results.get(index) else {
        return;
    };
    let mut text = format!(
        "Провайдер: {}\nМодель: {}\nСтатус: {}\nTTFT: {}\nГенерация: {}\nТокены: {} (рассуждения: {})\nTPS: {}\n",
        entry.provider,
        entry.model,
        status_label(entry.status),
        format_duration(entry.metrics.ttft),
        format_duration(entry.metrics.generation),
        entry.metrics.tokens,
        entry.metrics.reasoning,
        entry
            .metrics
            .tps()
            .map_or_else(|| "—".into(), |value| format!("{value:.1}")),
    );
    if let Some(error) = &entry.error {
        text.push_str("\nОшибка:\n");
        text.push_str(&error.to_string().replace(". ", ".\n"));
    }
    frame.render_widget(
        Paragraph::new(text)
            .block(Block::bordered().title("Подробности"))
            .wrap(Wrap { trim: false })
            .scroll((app.scroll_offset, 0)),
        area,
    );
}

fn render_providers(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let rows = Layout::vertical([Constraint::Min(5), Constraint::Length(2)]).split(area);
    let visible = rows[0].height.saturating_sub(3).max(1) as usize;
    let offset = app
        .provider_cursor
        .saturating_sub(visible.saturating_sub(1));
    let table_rows = app
        .providers
        .iter()
        .enumerate()
        .skip(offset)
        .take(visible)
        .map(|(index, provider)| {
            let cursor = if index == app.provider_cursor {
                "▶"
            } else {
                " "
            };
            let selected = if app.is_selected(index) { "x" } else { " " };
            let row = Row::new([
                Cell::from(format!("{cursor} [{selected}] {}", provider.name)),
                Cell::from(provider.base_url.as_str()),
                Cell::from(provider.masked_key()),
            ]);
            if index == app.provider_cursor {
                row.style(Style::default().bg(Color::DarkGray))
            } else {
                row
            }
        });
    let table = Table::new(
        table_rows,
        [
            Constraint::Length(24),
            Constraint::Min(30),
            Constraint::Length(24),
        ],
    )
    .header(
        Row::new(["Провайдер", "Base URL", "API-ключ"])
            .style(Style::default().add_modifier(Modifier::BOLD)),
    )
    .block(Block::bordered().title("Провайдеры"));
    frame.render_widget(table, rows[0]);
    frame.render_widget(
        Paragraph::new("a — добавить   e — изменить   d — удалить   Enter — запустить   q — выход"),
        rows[1],
    );

    if let Some(form) = &app.form {
        render_form(frame, form, area);
    } else if app.confirm_delete {
        let modal = modal_area(area, 62, 5);
        frame.render_widget(Clear, modal);
        frame.render_widget(
            Paragraph::new("Удалить выбранного провайдера?\ny — да   n/Esc — нет")
                .block(Block::bordered().title("Подтверждение")),
            modal,
        );
    }
}

fn render_form(frame: &mut Frame, form: &ProviderForm, area: ratatui::layout::Rect) {
    let masked_key = Provider {
        name: String::new(),
        base_url: String::new(),
        api_key: form.api_key.clone(),
    }
    .masked_key();
    let fields = [
        ("Имя", form.name.as_str()),
        ("Base URL", form.base_url.as_str()),
        ("API-ключ", masked_key.as_str()),
    ];
    let mut lines: Vec<Line> = fields
        .into_iter()
        .enumerate()
        .map(|(index, (label, value))| {
            let cursor = if form.active_field == index {
                "▶"
            } else {
                " "
            };
            let line = Line::from(format!("{cursor} {label}: {value}"));
            if form.active_field == index {
                line.style(
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                line
            }
        })
        .collect();
    lines.push(Line::from(""));
    lines.push(Line::from(
        "Tab — следующее поле   Ctrl+U — очистить   Enter — сохранить   Esc — отмена",
    ));
    if let Some(error) = &form.error {
        lines.push(Line::from(format!("Ошибка: {error}")).style(Style::default().fg(Color::Red)));
    }

    let title = if form.editing.is_some() {
        "Изменить провайдера"
    } else {
        "Добавить провайдера"
    };
    let modal = modal_area(area, 76, 10);
    frame.render_widget(Clear, modal);
    frame.render_widget(
        Paragraph::new(lines)
            .block(Block::bordered().title(title))
            .wrap(Wrap { trim: false }),
        modal,
    );
}

fn modal_area(area: ratatui::layout::Rect, width: u16, height: u16) -> ratatui::layout::Rect {
    let vertical = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(height.min(area.height)),
        Constraint::Fill(1),
    ])
    .split(area);
    Layout::horizontal([
        Constraint::Fill(1),
        Constraint::Length(width.min(area.width)),
        Constraint::Fill(1),
    ])
    .split(vertical[1])[1]
}
