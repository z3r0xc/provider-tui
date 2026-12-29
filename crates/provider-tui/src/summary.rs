use crate::app::App;
use provider_core::{
    run::ResultEntry,
    summary::{ProviderSummary, summarize},
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Cell, Paragraph, Row, Table},
};

fn summary_cursor_offset(groups: &[ProviderSummary], cursor: usize, visible: usize) -> usize {
    let rows = groups.iter().flat_map(|group| {
        std::iter::once((None, 2)).chain(group.model_indices.iter().map(|index| (Some(*index), 1)))
    });
    let row_count = rows.clone().count();
    let Some(selected) = rows.clone().position(|(index, _)| index == Some(cursor)) else {
        return 0;
    };
    let mut height = 0;
    let mut offset = selected;
    for (distance, (_, row_height)) in rows.rev().skip(row_count - selected - 1).enumerate() {
        if height + row_height > visible {
            break;
        }
        height += row_height;
        offset = selected - distance;
    }
    offset
}

pub fn render_summary<'a>(
    frame: &mut Frame,
    app: &'a App,
    area: Rect,
    row_renderer: impl Fn(&'a ResultEntry, f64) -> Row<'a>,
) {
    let rows = Layout::vertical([Constraint::Min(1), Constraint::Length(2)]).split(area);
    let visible = rows[0].height.saturating_sub(3).max(1) as usize;
    let groups = summarize(&app.run.results);
    let max_tps = app
        .run
        .results
        .iter()
        .filter_map(|entry| entry.metrics.tps())
        .fold(0.0_f64, f64::max);

    let cursor_offset = summary_cursor_offset(&groups, app.result_cursor, visible);
    let offset = (app.scroll_offset as usize).max(cursor_offset);

    let row_renderer = &row_renderer;
    let table_rows = groups
        .into_iter()
        .flat_map(|group| {
            let ProviderSummary {
                name,
                total,
                done,
                errors,
                average_tps,
                best_model: best_model_entry,
                model_indices,
            } = group;
            let average = average_tps.map_or_else(|| "—".into(), |tps| format!("ср. {tps:.1}"));
            let best =
                best_model_entry.map_or_else(|| "—".into(), |(_, tps)| format!("{tps:.1} TPS"));
            let header = Row::new([
                Cell::from(name).style(
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                ),
                Cell::from(format!("{total} моделей")),
                Cell::from(format!("✔ {done} · ✖ {errors}")),
                Cell::from(average),
                Cell::default(),
                Cell::default(),
                Cell::default(),
                Cell::from(best),
                Cell::default(),
            ])
            .bottom_margin(1);
            let model_rows = model_indices.into_iter().map(move |index| {
                let entry = &app.run.results[index];
                let mut row = row_renderer(entry, max_tps);
                if index == app.result_cursor {
                    row = row.style(Style::default().bg(Color::DarkGray));
                }
                (1, row)
            });
            std::iter::once((2, header)).chain(model_rows)
        })
        .skip(offset)
        .scan(0, |height, (row_height, row)| {
            if *height + row_height > visible {
                None
            } else {
                *height += row_height;
                Some(row)
            }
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
            Constraint::Length(14),
            Constraint::Length(14),
        ],
    )
    .header(header)
    .block(Block::bordered().title("Сводка"));
    frame.render_widget(table, rows[0]);
    frame.render_widget(
        Paragraph::new("r — повторить   Esc — провайдеры   q — выход"),
        rows[1],
    );
}
