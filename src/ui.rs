use crate::{
    app::{App, ProviderForm, ResultEntry, RunStatus, Screen},
    config::Provider,
};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, Cell, Clear, Paragraph, Row, Table, Wrap},
};
use std::{cmp::Ordering, collections::BTreeMap, time::Duration};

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
        Screen::Summary => render_summary(frame, app, area),
    }
}

fn render_results(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let rows = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(2),
    ])
    .split(area);
    render_header(frame, app, rows[0]);

    let max_tps = app
        .results
        .iter()
        .filter_map(|entry| entry.metrics.tps())
        .fold(0.0_f64, f64::max);
    let selected = match &app.screen {
        Screen::Details(index) => Some(*index),
        _ => Some(app.result_cursor),
    };
    let table_rows = app.results.iter().enumerate().map(|(index, entry)| {
        let mut row = result_row(entry, max_tps);
        if selected == Some(index) {
            row = row.style(Style::default().bg(Color::DarkGray));
        }
        row
    });
    let header = Row::new([
        "Provider",
        "Model",
        "Status",
        "TTFT",
        "Generation",
        "Tokens",
        "Reasoning",
        "TPS",
        "Speed",
    ])
    .style(Style::default().add_modifier(Modifier::BOLD));
    let table = Table::new(
        table_rows,
        [
            Constraint::Length(14),
            Constraint::Min(16),
            Constraint::Length(10),
            Constraint::Length(9),
            Constraint::Length(11),
            Constraint::Length(8),
            Constraint::Length(10),
            Constraint::Length(8),
            Constraint::Length(14),
        ],
    )
    .header(header)
    .block(Block::bordered().title("Models"));
    frame.render_widget(table, rows[1]);

    let footer = match &app.screen {
        Screen::Details(_) => "Esc — назад   q — выход",
        _ => "↑/↓ — выбор   Enter — подробнее   Esc — провайдеры   q — выход",
    };
    frame.render_widget(Paragraph::new(footer), rows[2]);

    if let Screen::Details(index) = &app.screen {
        frame.render_widget(Clear, rows[1]);
        render_details(frame, app, *index, rows[1]);
    }
}

fn render_header(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let (mut waiting, mut running, mut done, mut errors) = (0, 0, 0, 0);
    for entry in &app.results {
        match &entry.status {
            RunStatus::Waiting => waiting += 1,
            RunStatus::Running => running += 1,
            RunStatus::Done => done += 1,
            RunStatus::Error => errors += 1,
        }
    }
    let text = format!(
        "{} моделей   ⏳ {waiting}   ● {running}   ✔ {done}   ✖ {errors}",
        app.results.len()
    );
    frame.render_widget(
        Paragraph::new(text).block(Block::bordered().title("Проверка провайдеров")),
        area,
    );
}

fn result_row(entry: &ResultEntry, max_tps: f64) -> Row<'_> {
    let (icon, label, color) = match &entry.status {
        RunStatus::Waiting => ("⏳", "Waiting", Color::Yellow),
        RunStatus::Running => ("●", "Running", Color::Cyan),
        RunStatus::Done => ("✔", "Done", Color::Green),
        RunStatus::Error => ("✖", "Error", Color::Red),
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
    let Some(entry) = app.results.get(index) else {
        return;
    };
    let mut text = format!(
        "Провайдер: {}\nМодель: {}\nСтатус: {:?}\nTTFT: {}\nГенерация: {}\nТокены: {} (reasoning: {})\nTPS: {}\n",
        entry.provider,
        entry.model,
        entry.status,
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

fn render_summary(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let mut successful: Vec<&ResultEntry> = app
        .results
        .iter()
        .filter(|entry| entry.status == RunStatus::Done && entry.metrics.tps().is_some())
        .collect();
    successful.sort_by(|left, right| {
        right
            .metrics
            .tps()
            .partial_cmp(&left.metrics.tps())
            .unwrap_or(Ordering::Equal)
    });

    let mut best_by_provider = BTreeMap::<&str, &ResultEntry>::new();
    for entry in successful.iter().copied() {
        best_by_provider.entry(&entry.provider).or_insert(entry);
    }

    let mut lines = vec![Line::from("Лучшая модель каждого провайдера:")];
    if best_by_provider.is_empty() {
        lines.push(Line::from("Нет успешных результатов."));
    } else {
        lines.extend(best_by_provider.into_values().map(|entry| {
            Line::from(format!(
                "{}: {} — {:.1} TPS",
                entry.provider,
                entry.model,
                entry.metrics.tps().unwrap_or(0.0)
            ))
        }));
    }
    lines.push(Line::from(""));
    lines.push(Line::from("Топ 3 overall:"));
    lines.extend(successful.iter().take(3).enumerate().map(|(index, entry)| {
        Line::from(format!(
            "{}. {} / {} — {:.1} TPS",
            index + 1,
            entry.provider,
            entry.model,
            entry.metrics.tps().unwrap_or(0.0)
        ))
    }));

    let rows = Layout::vertical([Constraint::Min(1), Constraint::Length(2)]).split(area);
    frame.render_widget(
        Paragraph::new(lines)
            .block(Block::bordered().title("Сводка"))
            .wrap(Wrap { trim: false })
            .scroll((app.scroll_offset, 0)),
        rows[0],
    );
    frame.render_widget(
        Paragraph::new("r — повторить   Esc — провайдеры   q — выход"),
        rows[1],
    );
}

fn render_providers(frame: &mut Frame, app: &App, area: ratatui::layout::Rect) {
    let rows = Layout::vertical([Constraint::Min(5), Constraint::Length(2)]).split(area);
    let table_rows = app.providers.iter().enumerate().map(|(index, provider)| {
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
        Row::new(["Provider", "Base URL", "API key"])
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
        ("Name", form.name.as_str()),
        ("Base URL", form.base_url.as_str()),
        ("API key", masked_key.as_str()),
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
        "Tab — следующее поле   Enter — сохранить   Esc — отмена",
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
