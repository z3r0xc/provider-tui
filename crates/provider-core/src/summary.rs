use crate::run::{ResultEntry, RunStatus};
use std::{cmp::Ordering, collections::BTreeMap};

#[derive(Clone, Debug)]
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

pub fn ordered_model_indices(results: &[ResultEntry]) -> Vec<usize> {
    summarize(results)
        .into_iter()
        .flat_map(|group| group.model_indices)
        .collect()
}
