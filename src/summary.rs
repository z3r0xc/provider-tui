use crate::app::{App, ResultEntry, RunStatus};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Cell, Paragraph, Row, Table},
};
use std::{cmp::Ordering, collections::BTreeMap};

pub struct ProviderSummary {
    pub name: String,
    pub total: usize,
    pub done: usize,
    pub errors: usize,
    pub average_tps: Option<f64>,
    pub best_model: Option<(String, f64)>,
    pub model_indices: Vec<usize>,
}

pub fn summarize(results: &[ResultEntry]) -> Vec<ProviderSummary> {
    let mut grouped = BTreeMap::<&str, Vec<usize>>::new();
    for (index, entry) in results.iter().enumerate() {
        grouped.entry(&entry.provider).or_default().push(index);
    }

    grouped
        .into_iter()
        .map(|(name, model_indices)| summarize_provider(name, results, model_indices))
        .collect()
}

fn summarize_provider(
    name: &str,
    results: &[ResultEntry],
    mut model_indices: Vec<usize>,
) -> ProviderSummary {
    model_indices.sort_by(|left, right| compare_models(&results[*left], &results[*right]));

    let mut done = 0;
    let mut errors = 0;
    let mut tps_sum = 0.0;
    let mut tps_count = 0;
    for index in &model_indices {
        let entry = &results[*index];
        match entry.status {
            RunStatus::Done => done += 1,
            RunStatus::Error => errors += 1,
            RunStatus::Running | RunStatus::Waiting => {}
        }
        if entry.status == RunStatus::Done
            && let Some(tps) = entry.metrics.tps()
        {
            tps_sum += tps;
            tps_count += 1;
        }
    }
    let average_tps = (tps_count > 0).then(|| tps_sum / tps_count as f64);
    let best_model = model_indices.iter().find_map(|index| {
        let entry = &results[*index];
        if entry.status == RunStatus::Done {
            entry.metrics.tps().map(|tps| (entry.model.clone(), tps))
        } else {
            None
        }
    });

    ProviderSummary {
        name: name.into(),
        total: model_indices.len(),
        done,
        errors,
        average_tps,
        best_model,
        model_indices,
    }
}

fn compare_models(left: &ResultEntry, right: &ResultEntry) -> Ordering {
    status_rank(left.status)
        .cmp(&status_rank(right.status))
        .then_with(|| {
            if left.status == RunStatus::Done {
                right
                    .metrics
                    .tps()
                    .unwrap_or(f64::NEG_INFINITY)
                    .partial_cmp(&left.metrics.tps().unwrap_or(f64::NEG_INFINITY))
                    .unwrap_or(Ordering::Equal)
            } else {
                Ordering::Equal
            }
        })
        .then_with(|| left.model.cmp(&right.model))
}

fn status_rank(status: RunStatus) -> u8 {
    match status {
        RunStatus::Done => 0,
        RunStatus::Running => 1,
        RunStatus::Waiting => 2,
        RunStatus::Error => 3,
    }
}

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

pub fn ordered_model_indices(results: &[ResultEntry]) -> Vec<usize> {
    summarize(results)
        .into_iter()
        .flat_map(|group| group.model_indices)
        .collect()
}

pub fn render_summary<'a>(
    frame: &mut Frame,
    app: &'a App,
    area: Rect,
    row_renderer: impl Fn(&'a ResultEntry, f64) -> Row<'a>,
) {
    let rows = Layout::vertical([Constraint::Min(1), Constraint::Length(2)]).split(area);
    let visible = rows[0].height.saturating_sub(3).max(1) as usize;
    let groups = summarize(&app.results);
    let max_tps = app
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
                best_model,
                model_indices,
            } = group;
            let (best_model, best_tps) = best_model
                .map(|(model, tps)| (model, Some(tps)))
                .unwrap_or_else(|| ("—".into(), None));
            let average = average_tps.map_or_else(|| "—".into(), |tps| format!("avg {tps:.1}"));
            let best = best_tps.map_or_else(|| "—".into(), |tps| format!("{tps:.1} TPS"));
            let header = Row::new([
                Cell::from(name).style(
                    Style::default()
                        .fg(Color::Magenta)
                        .add_modifier(Modifier::BOLD),
                ),
                Cell::from(format!("{total} моделей|{best_model}")),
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
                let entry = &app.results[index];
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
