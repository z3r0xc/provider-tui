use provider_core::{
    api::{ApiError, ModelMetrics},
    run::{ResultEntry, RunStatus},
    summary::{ordered_model_indices, summarize},
};
use std::time::Duration;

fn result(provider: &str, model: &str, status: RunStatus, tokens: u64) -> ResultEntry {
    let mut row = ResultEntry::new(provider.into(), model.into());
    row.status = status;
    row.metrics = ModelMetrics {
        total: Some(Duration::from_secs(4)),
        tokens,
        ..ModelMetrics::default()
    };
    row
}

#[test]
fn aggregates_all_models_and_sorts_deterministically() {
    let mut broken = result("local", "broken", RunStatus::Error, 0);
    broken.error = Some(ApiError::InvalidResponse("test failure".into()));
    let results = vec![
        result("remote", "remote-best", RunStatus::Done, 120),
        result("local", "local-medium", RunStatus::Done, 80),
        result("local", "local-fast", RunStatus::Done, 160),
        result("local", "local-slow", RunStatus::Done, 40),
        broken,
    ];
    let groups = summarize(&results);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].name, "local");
    assert_eq!(groups[0].total, 4);
    assert_eq!(groups[0].done, 3);
    assert_eq!(groups[0].errors, 1);
    assert_eq!(groups[0].average_tps, Some(70.0 / 3.0));
    assert_eq!(groups[0].best_model, Some(("local-fast".into(), 40.0)));
    let names: Vec<&str> = groups[0]
        .model_indices
        .iter()
        .map(|index| results[*index].model.as_str())
        .collect();
    assert_eq!(
        names,
        vec!["local-fast", "local-medium", "local-slow", "broken"]
    );
    assert_eq!(groups[1].name, "remote");
}

#[test]
fn ordered_model_indices_ranks_done_then_running_waiting_error() {
    let results = vec![
        result("local", "error", RunStatus::Error, 0),
        result("local", "waiting", RunStatus::Waiting, 0),
        result("local", "running", RunStatus::Running, 0),
        result("local", "fast", RunStatus::Done, 160),
        result("local", "slow", RunStatus::Done, 40),
    ];
    let names: Vec<&str> = ordered_model_indices(&results)
        .iter()
        .map(|index| results[*index].model.as_str())
        .collect();
    assert_eq!(names, vec!["fast", "slow", "running", "waiting", "error"]);
}

#[test]
fn equal_tps_falls_back_to_model_name() {
    let results = vec![
        result("local", "zeta", RunStatus::Done, 80),
        result("local", "alpha", RunStatus::Done, 80),
    ];
    let groups = summarize(&results);
    let names: Vec<&str> = groups[0]
        .model_indices
        .iter()
        .map(|index| results[*index].model.as_str())
        .collect();
    assert_eq!(names, vec!["alpha", "zeta"]);
}
