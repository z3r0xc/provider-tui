use provider_core::{
    api::{ApiError, ModelMetrics},
    history::{
        HistoryRecord, append_record, export_csv, export_json, load_history, now_ms, remove_record,
    },
    run::{ResultEntry, RunOptions, RunStatus},
    settings::SavedOptions,
};
use std::{
    fs,
    io::Write,
    path::PathBuf,
    time::Duration,
};

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "provider-core-history-{}-{name}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn entry(provider: &str, model: &str, status: RunStatus) -> ResultEntry {
    let mut entry = ResultEntry::new(provider.into(), model.into());
    entry.status = status;
    entry.metrics = ModelMetrics {
        ttft: Some(Duration::from_millis(250)),
        generation: Some(Duration::from_millis(1500)),
        total: Some(Duration::from_millis(4000)),
        tokens: 100,
        reasoning: 10,
        prompt_tokens: 5,
        chunks: 7,
        stream: true,
    };
    entry
}

fn record(id: &str) -> HistoryRecord {
    let mut results = vec![
        entry("acme, inc", "model \"x\"", RunStatus::Done),
        entry("local", "broken", RunStatus::Error),
        ResultEntry::new("local".into(), "pending".into()),
    ];
    results[1].error = Some(ApiError::Timeout);
    HistoryRecord::from_run(
        id.into(),
        1_000,
        5_000,
        &RunOptions::default(),
        &results,
    )
}

#[test]
fn record_from_run_maps_statuses_metrics_and_options() {
    let record = record("run-1");
    assert_eq!(record.id, "run-1");
    assert_eq!(record.started_at_ms, 1_000);
    assert_eq!(record.duration_ms, 5_000);
    assert_eq!(record.options, SavedOptions::default());
    assert_eq!(record.results.len(), 3);
    let done = &record.results[0];
    assert_eq!(done.status, "done");
    assert_eq!(done.metrics.ttft_ms, Some(250));
    assert_eq!(done.metrics.generation_ms, Some(1500));
    assert_eq!(done.metrics.total_ms, Some(4000));
    assert_eq!(done.metrics.tokens, 100);
    assert_eq!(done.metrics.reasoning, 10);
    assert_eq!(done.metrics.prompt_tokens, 5);
    assert_eq!(done.metrics.chunks, 7);
    assert!(done.metrics.stream);
    assert_eq!(done.error, None);
    assert_eq!(record.results[1].status, "error");
    assert_eq!(
        record.results[1].error.as_deref(),
        Some("запрос превысил таймаут")
    );
    assert_eq!(record.results[2].status, "waiting");
}

#[test]
fn now_ms_is_unix_time() {
    assert!(now_ms() > 1_700_000_000_000);
}

#[test]
fn append_and_load_round_trip_skipping_malformed_lines() {
    let dir = temp_dir("append");
    let path = dir.join("history.jsonl");
    assert!(load_history(&path).unwrap().is_empty());

    let first = record("run-1");
    let second = record("run-2");
    append_record(&path, &first).unwrap();
    {
        let mut file = fs::OpenOptions::new().append(true).open(&path).unwrap();
        writeln!(file, "not a json line").unwrap();
    }
    append_record(&path, &second).unwrap();
    assert_eq!(load_history(&path).unwrap(), vec![first, second]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn remove_record_rewrites_atomically_and_reports_missing() {
    let dir = temp_dir("remove");
    let path = dir.join("history.jsonl");
    let first = record("run-1");
    let second = record("run-2");
    append_record(&path, &first).unwrap();
    append_record(&path, &second).unwrap();

    assert!(remove_record(&path, "run-1").unwrap());
    assert_eq!(load_history(&path).unwrap(), vec![second.clone()]);
    assert!(!remove_record(&path, "missing").unwrap());
    assert_eq!(load_history(&path).unwrap(), vec![second]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn export_json_writes_pretty_record() {
    let dir = temp_dir("json");
    let path = dir.join("export.json");
    let record = record("run-1");
    export_json(&path, &record).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    assert!(text.contains("\n  \"id\": \"run-1\""));
    assert_eq!(serde_json::from_str::<HistoryRecord>(&text).unwrap(), record);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn export_csv_escapes_fields_and_formats_tps() {
    let dir = temp_dir("csv");
    let path = dir.join("export.csv");
    let mut results = vec![
        entry("acme, inc", "model \"x\"", RunStatus::Done),
        entry("local", "broken", RunStatus::Error),
    ];
    results[0].error = None;
    results[1].metrics = ModelMetrics::default();
    results[1].error = Some(ApiError::InvalidResponse(
        "ошибка, \"плохо\"".into(),
    ));
    let record = HistoryRecord::from_run(
        "run-1".into(),
        1_000,
        5_000,
        &RunOptions::default(),
        &results,
    );
    export_csv(&path, &record).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(
        lines[0],
        "provider,model,status,ttft_ms,generation_ms,total_ms,tokens,reasoning,prompt_tokens,tps,error"
    );
    assert_eq!(
        lines[1],
        "\"acme, inc\",\"model \"\"x\"\"\",done,250,1500,4000,100,10,5,25.00,"
    );
    assert_eq!(
        lines[2],
        "local,broken,error,,,,0,0,0,,\"некорректный ответ: ошибка, \"\"плохо\"\"\""
    );
    let _ = fs::remove_dir_all(dir);
}
