use provider_core::{
    config::Provider,
    history::{HistoryEntry, HistoryRecord},
    run::{ResultEntry, RunStatus},
    settings::SavedOptions,
    summary::{ProviderSummary, summarize},
};
use serde_json::{Value, json};
use std::time::Duration;

pub fn parse_filters(input: &str) -> Vec<String> {
    input
        .split([',', '\n', '\r'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn status_name(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Waiting => "waiting",
        RunStatus::Running => "running",
        RunStatus::Done => "done",
        RunStatus::Error => "error",
    }
}

pub fn status_text(status: RunStatus) -> &'static str {
    match status {
        RunStatus::Waiting => "Ожидание",
        RunStatus::Running => "Выполнение",
        RunStatus::Done => "Готово",
        RunStatus::Error => "Ошибка",
    }
}

pub fn stored_status_text(status: &str) -> String {
    match status {
        "done" => "Готово".into(),
        "error" => "Ошибка".into(),
        "waiting" => "Ожидание".into(),
        "running" => "Выполнение".into(),
        other => other.into(),
    }
}

fn duration_ms(value: Option<Duration>) -> f64 {
    value.map(|value| value.as_secs_f64() * 1000.0).unwrap_or(-1.0)
}

fn stored_ms(value: Option<u64>) -> f64 {
    value.map(|value| value as f64).unwrap_or(-1.0)
}

fn tps_or_invalid(tokens: u64, total_ms: Option<u64>) -> f64 {
    match (tokens, total_ms) {
        (tokens, Some(total)) if tokens > 0 && total > 0 => {
            let tps = tokens as f64 / total as f64 * 1000.0;
            if tps.is_finite() { tps } else { -1.0 }
        }
        _ => -1.0,
    }
}

pub fn result_row(entry: &ResultEntry) -> Value {
    let metrics = &entry.metrics;
    json!({
        "provider": entry.provider.as_str(),
        "model": entry.model.as_str(),
        "modelBrand": crate::bridge::brand_for_model(entry.model.as_str()),
        "status": status_name(entry.status),
        "statusText": status_text(entry.status),
        "ttftMs": duration_ms(metrics.ttft),
        "generationMs": duration_ms(metrics.generation),
        "totalMs": duration_ms(metrics.total),
        "tokens": metrics.tokens,
        "reasoning": metrics.reasoning,
        "promptTokens": metrics.prompt_tokens,
        "chunks": metrics.chunks,
        "stream": metrics.stream,
        "tps": metrics.tps().filter(|value| value.is_finite()).unwrap_or(-1.0),
        "error": entry.error.as_ref().map(ToString::to_string).unwrap_or_default(),
        "active": entry.status == RunStatus::Running,
    })
}

pub fn summary_row(group: &ProviderSummary) -> Value {
    let avg_tps = group
        .average_tps
        .filter(|value| value.is_finite())
        .unwrap_or(-1.0);
    let (best_model, best_tps) = match &group.best_model {
        Some((model, tps)) if tps.is_finite() => (model.as_str(), *tps),
        _ => ("", -1.0),
    };
    json!({
        "name": group.name.as_str(),
        "total": group.total,
        "done": group.done,
        "errors": group.errors,
        "avgTps": avg_tps,
        "bestModel": best_model,
        "bestTps": best_tps,
    })
}

/// Returns `(results, summary)` as JSON arrays in the display order of `summarize`.
pub fn run_views(results: &[ResultEntry]) -> (Value, Value) {
    let groups = summarize(results);
    let mut rows = Vec::with_capacity(results.len());
    for group in &groups {
        for &index in &group.model_indices {
            rows.push(result_row(&results[index]));
        }
    }
    let summary = groups.iter().map(summary_row).collect::<Vec<_>>();
    (Value::Array(rows), Value::Array(summary))
}

pub fn history_row(entry: &HistoryEntry) -> Value {
    let metrics = &entry.metrics;
    json!({
        "provider": entry.provider.as_str(),
        "model": entry.model.as_str(),
        "modelBrand": crate::bridge::brand_for_model(entry.model.as_str()),
        "status": entry.status.as_str(),
        "statusText": stored_status_text(&entry.status),
        "ttftMs": stored_ms(metrics.ttft_ms),
        "generationMs": stored_ms(metrics.generation_ms),
        "totalMs": stored_ms(metrics.total_ms),
        "tokens": metrics.tokens,
        "reasoning": metrics.reasoning,
        "promptTokens": metrics.prompt_tokens,
        "chunks": metrics.chunks,
        "stream": metrics.stream,
        "tps": tps_or_invalid(metrics.tokens, metrics.total_ms),
        "error": entry.error.as_deref().unwrap_or(""),
        "active": false,
    })
}

pub fn settings_value(options: &SavedOptions) -> Value {
    json!({
        "filters": options.filters,
        "prompt": options.prompt.as_str(),
        "maxTokens": options.max_tokens,
        "concurrency": options.concurrency,
        "timeoutSecs": options.timeout_secs,
    })
}

pub fn history_record_value(record: &HistoryRecord) -> Value {
    let rows = record
        .results
        .iter()
        .map(history_row)
        .collect::<Vec<_>>();
    json!({
        "id": record.id.as_str(),
        "startedAtMs": record.started_at_ms as f64,
        "durationMs": record.duration_ms,
        "options": settings_value(&record.options),
        "results": rows,
    })
}

pub fn history_list(records: &[HistoryRecord]) -> Value {
    Value::Array(records.iter().map(history_record_value).collect())
}

pub fn providers_list(providers: &[Provider], selected: &[bool]) -> Value {
    let rows = providers
        .iter()
        .enumerate()
        .map(|(index, provider)| {
            json!({
                "name": provider.name.as_str(),
                "baseUrl": provider.base_url.as_str(),
                "maskedKey": provider.masked_key(),
                "selected": selected.get(index).copied().unwrap_or(false),
                "brand": crate::bridge::brand_for_url(&provider.base_url),
            })
        })
        .collect::<Vec<_>>();
    Value::Array(rows)
}

pub fn sort_history_desc(records: &mut [HistoryRecord]) {
    records.sort_by_key(|record| std::cmp::Reverse(record.started_at_ms));
}

#[cfg(test)]
mod tests {
    use super::*;
    use provider_core::{
        api::{ApiError, ModelMetrics},
        history::HistoryMetrics,
    };

    fn done_entry() -> ResultEntry {
        let mut entry = ResultEntry::new("alpha".into(), "model-a".into());
        entry.status = RunStatus::Done;
        entry.metrics = ModelMetrics {
            ttft: Some(Duration::from_millis(250)),
            generation: Some(Duration::from_millis(500)),
            total: Some(Duration::from_millis(750)),
            tokens: 30,
            reasoning: 4,
            prompt_tokens: 12,
            chunks: 7,
            stream: true,
        };
        entry
    }

    #[test]
    fn parse_filters_trims_and_drops_empty() {
        assert_eq!(
            parse_filters(" gpt-4 , ,\nclaude\r\n  llama  "),
            vec!["gpt-4", "claude", "llama"]
        );
        assert!(parse_filters(" , \n ").is_empty());
    }

    #[test]
    fn status_labels_are_russian() {
        assert_eq!(status_name(RunStatus::Done), "done");
        assert_eq!(status_text(RunStatus::Waiting), "Ожидание");
        assert_eq!(status_text(RunStatus::Running), "Выполнение");
        assert_eq!(status_text(RunStatus::Done), "Готово");
        assert_eq!(status_text(RunStatus::Error), "Ошибка");
        assert_eq!(stored_status_text("done"), "Готово");
        assert_eq!(stored_status_text("error"), "Ошибка");
        assert_eq!(stored_status_text("waiting"), "Ожидание");
        assert_eq!(stored_status_text("running"), "Выполнение");
        assert_eq!(stored_status_text("other"), "other");
    }

    #[test]
    fn result_row_done_converts_all_metrics() {
        let row = result_row(&done_entry());
        assert_eq!(row["provider"], "alpha");
        assert_eq!(row["model"], "model-a");
        assert_eq!(row["status"], "done");
        assert_eq!(row["statusText"], "Готово");
        assert_eq!(row["ttftMs"], 250.0);
        assert_eq!(row["generationMs"], 500.0);
        assert_eq!(row["totalMs"], 750.0);
        assert_eq!(row["tokens"], 30);
        assert_eq!(row["reasoning"], 4);
        assert_eq!(row["promptTokens"], 12);
        assert_eq!(row["chunks"], 7);
        assert_eq!(row["stream"], true);
        assert_eq!(row["tps"], 40.0);
        assert_eq!(row["error"], "");
        assert_eq!(row["active"], false);
    }

    #[test]
    fn result_row_missing_values_use_minus_one() {
        let mut entry = ResultEntry::new("beta".into(), "model-b".into());
        entry.status = RunStatus::Error;
        entry.error = Some(ApiError::Timeout);
        let row = result_row(&entry);
        assert_eq!(row["status"], "error");
        assert_eq!(row["statusText"], "Ошибка");
        assert_eq!(row["ttftMs"], -1.0);
        assert_eq!(row["generationMs"], -1.0);
        assert_eq!(row["totalMs"], -1.0);
        assert_eq!(row["tps"], -1.0);
        assert_eq!(row["error"], "запрос превысил таймаут");
        assert_eq!(row["active"], false);
    }

    #[test]
    fn running_row_is_active() {
        let mut entry = ResultEntry::new("alpha".into(), "model-a".into());
        entry.status = RunStatus::Running;
        assert_eq!(result_row(&entry)["active"], true);
    }

    #[test]
    fn run_views_follow_summary_order_and_aggregate() {
        let mut slow = done_entry();
        slow.model = "slow".into();
        slow.metrics.tokens = 10;
        slow.metrics.total = Some(Duration::from_secs(1));

        let mut fast = done_entry();
        fast.model = "fast".into();
        fast.metrics.tokens = 100;
        fast.metrics.total = Some(Duration::from_secs(1));

        let mut failed = ResultEntry::new("alpha".into(), "broken".into());
        failed.status = RunStatus::Error;

        let results = vec![slow, failed, fast];
        let (rows, summary) = run_views(&results);
        let rows = rows.as_array().unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["model"], "fast");
        assert_eq!(rows[1]["model"], "slow");
        assert_eq!(rows[2]["model"], "broken");

        let summary = summary.as_array().unwrap();
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0]["name"], "alpha");
        assert_eq!(summary[0]["total"], 3);
        assert_eq!(summary[0]["done"], 2);
        assert_eq!(summary[0]["errors"], 1);
        assert_eq!(summary[0]["avgTps"], 55.0);
        assert_eq!(summary[0]["bestModel"], "fast");
        assert_eq!(summary[0]["bestTps"], 100.0);
    }

    #[test]
    fn summary_without_tps_uses_invalid_sentinels() {
        let mut entry = ResultEntry::new("alpha".into(), "model-a".into());
        entry.status = RunStatus::Error;
        let (_, summary) = run_views(std::slice::from_ref(&entry));
        let summary = summary.as_array().unwrap();
        assert_eq!(summary[0]["avgTps"], -1.0);
        assert_eq!(summary[0]["bestModel"], "");
        assert_eq!(summary[0]["bestTps"], -1.0);
    }

    #[test]
    fn history_record_converts_options_and_rows() {
        let mut entry = done_entry();
        entry.error = None;
        let options = provider_core::run::RunOptions {
            filters: vec!["gpt".into(), "llama".into()],
            prompt: "привет".into(),
            max_tokens: 64,
            concurrency: 2,
            timeout: Duration::from_secs(30),
        };
        let record = HistoryRecord::from_run("42".into(), 1_700_000_000_000, 750, &options, &[entry]);
        let value = history_record_value(&record);
        assert_eq!(value["id"], "42");
        assert_eq!(value["startedAtMs"], 1_700_000_000_000.0);
        assert_eq!(value["durationMs"], 750);
        assert_eq!(value["options"]["filters"], json!(["gpt", "llama"]));
        assert_eq!(value["options"]["prompt"], "привет");
        assert_eq!(value["options"]["maxTokens"], 64);
        assert_eq!(value["options"]["concurrency"], 2);
        assert_eq!(value["options"]["timeoutSecs"], 30.0);
        let row = &value["results"][0];
        assert_eq!(row["provider"], "alpha");
        assert_eq!(row["status"], "done");
        assert_eq!(row["statusText"], "Готово");
        assert_eq!(row["ttftMs"], 250.0);
        assert_eq!(row["tps"], 40.0);
        assert_eq!(row["error"], "");
        assert_eq!(row["active"], false);
    }

    #[test]
    fn history_row_without_total_has_invalid_tps() {
        let entry = HistoryEntry {
            provider: "alpha".into(),
            model: "m".into(),
            status: "error".into(),
            metrics: HistoryMetrics {
                ttft_ms: None,
                generation_ms: None,
                total_ms: None,
                tokens: 0,
                reasoning: 0,
                prompt_tokens: 0,
                chunks: 0,
                stream: false,
            },
            error: Some("сбой".into()),
        };
        let row = history_row(&entry);
        assert_eq!(row["tps"], -1.0);
        assert_eq!(row["ttftMs"], -1.0);
        assert_eq!(row["statusText"], "Ошибка");
        assert_eq!(row["error"], "сбой");
    }

    #[test]
    fn rows_expose_model_brand() {
        for (model, brand) in [
            ("gpt-4.1", "openai"),
            ("glm-5.3", "zhipu"),
            ("deepseek-v4", "deepseek"),
            ("claude-opus-4", "anthropic"),
            ("qwen-max", "qwen"),
            ("model-a", "server"),
        ] {
            let mut entry = done_entry();
            entry.model = model.into();
            assert_eq!(result_row(&entry)["modelBrand"], brand, "result {model}");
            let history = HistoryEntry {
                provider: "alpha".into(),
                model: model.into(),
                status: "done".into(),
                metrics: HistoryMetrics {
                    ttft_ms: None,
                    generation_ms: None,
                    total_ms: None,
                    tokens: 0,
                    reasoning: 0,
                    prompt_tokens: 0,
                    chunks: 0,
                    stream: false,
                },
                error: None,
            };
            assert_eq!(history_row(&history)["modelBrand"], brand, "history {model}");
        }
    }

    #[test]
    fn history_is_sorted_newest_first() {
        let options = provider_core::run::RunOptions::default();
        let old = HistoryRecord::from_run("old".into(), 100, 1, &options, &[]);
        let new = HistoryRecord::from_run("new".into(), 300, 1, &options, &[]);
        let mid = HistoryRecord::from_run("mid".into(), 200, 1, &options, &[]);
        let mut records = vec![old, new, mid];
        sort_history_desc(&mut records);
        let ids: Vec<&str> = records.iter().map(|record| record.id.as_str()).collect();
        assert_eq!(ids, vec!["new", "mid", "old"]);
        let list = history_list(&records);
        assert_eq!(list[0]["id"], "new");
    }

    #[test]
    fn providers_list_masks_keys_and_carries_selection() {
        let providers = vec![
            Provider {
                name: "alpha".into(),
                base_url: "https://api.example.com/v1".into(),
                api_key: "sk-1234567890abcdef".into(),
            },
            Provider {
                name: "beta".into(),
                base_url: "https://beta.example.com/v1".into(),
                api_key: "short".into(),
            },
        ];
        let value = providers_list(&providers, &[true, false]);
        assert_eq!(value[0]["name"], "alpha");
        assert_eq!(value[0]["baseUrl"], "https://api.example.com/v1");
        assert_eq!(value[0]["maskedKey"], "sk-12345…cdef");
        assert_eq!(value[0]["selected"], true);
        assert_eq!(value[0]["brand"], "server");
        assert_eq!(value[1]["maskedKey"], "***");
        assert_eq!(value[1]["selected"], false);
        assert_eq!(value[1]["brand"], "server");
    }

    #[test]
    fn settings_value_exposes_defaults() {
        let value = settings_value(&SavedOptions::default());
        assert_eq!(value["filters"], json!([]));
        assert_eq!(value["maxTokens"], 128);
        assert_eq!(value["concurrency"], 3);
        assert_eq!(value["timeoutSecs"], 120.0);
        assert!(value["prompt"].as_str().unwrap().contains("искусственного интеллекта"));
    }
}
