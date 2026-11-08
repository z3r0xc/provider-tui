# Complete Provider Summary Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the best/top-3 summary with a grouped table of every model and provider statistics, while adding only running-state animation.

**Architecture:** Pure grouping and aggregation lives in `summary.rs`; deterministic spinner frames live in `motion.rs`. Existing `result_row`, result state, 100 ms event loop, detail navigation and scroll state are reused without new dependencies or secrets.

**Tech Stack:** Rust, Ratatui 0.30 `Table`/`Row`/`Line`/`Span`, Tokio, cargo test, cargo llvm-cov, assay.

## Global Constraints

- Show every model, including errors; no top-3 truncation.
- Provider headers contain total models, Done/Error, average TPS and best model/TPS.
- Providers sort by name; successful models sort by descending TPS, then waiting/running, then errors; ties sort by model name.
- Only running-state animation is allowed; summary and keyboard actions remain static.
- `PROVIDER_TUI_REDUCED_MOTION=1` renders static `●` instead of spinner frames.
- No new dependencies, network calls, filesystem operations or full API keys in output/tests.
- Preserve existing CLI, config, metrics, detail navigation and terminal restoration.
- Use TDD red-green order and `assay` before every commit.
- Push/PR only if a GitHub remote exists; otherwise report the exact blocker.

---

### Task 1: Deterministic reduced-motion spinner

**Files:**
- Create: `src/motion.rs`, `tests/motion.rs`
- Modify: `src/lib.rs`

**Interfaces:**
- Produces: `pub fn frame(elapsed: std::time::Duration, reduced_motion: bool) -> &'static str`.

- [ ] **Step 1: Write failing motion tests**

`tests/motion.rs`:

```rust
use provider_tui::motion::frame;
use std::time::Duration;

#[test]
fn frames_are_deterministic_and_linear() {
    assert_eq!(frame(Duration::ZERO, false), "⠋");
    assert_eq!(frame(Duration::from_millis(100), false), "⠙");
    assert_eq!(frame(Duration::from_millis(900), false), "⠏");
    assert_eq!(frame(Duration::from_millis(1000), false), "⠋");
    assert_eq!(frame(Duration::from_millis(1250), false), "⠙");
}

#[test]
fn reduced_motion_is_a_static_running_indicator() {
    for elapsed in [Duration::ZERO, Duration::from_millis(100), Duration::from_secs(60)] {
        assert_eq!(frame(elapsed, true), "●");
    }
}
```

- [ ] **Step 2: Verify red**

Run: `cargo test --test motion`
Expected: compilation fails because `provider_tui::motion` does not exist.

- [ ] **Step 3: Implement the minimal frame selector**

`src/lib.rs` adds `pub mod motion;`. `src/motion.rs` contains exactly:

```rust
const FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

pub fn frame(elapsed: std::time::Duration, reduced_motion: bool) -> &'static str {
    if reduced_motion {
        return "●";
    }
    FRAMES[(elapsed.as_millis() / 100) as usize % FRAMES.len()]
}
```

- [ ] **Step 4: Verify green**

Run: `cargo test --test motion`
Expected: both tests pass.

- [ ] **Step 5: Run assay and commit**

Generate `lcov.info` with `cargo llvm-cov --test motion --lcov --output-path lcov.info` and the explicit LLVM tools already installed in `target/llvm-tools`. Run assay on `src/motion.rs,tests/motion.rs`, threshold 10, real coverage, duplication enabled and mutation `scan`.

```bash
git add src/lib.rs src/motion.rs tests/motion.rs
git commit -m "feat(motion): add reduced-motion spinner frames"
```

---

### Task 2: Grouped all-model summary

**Files:**
- Create: `src/summary.rs`, `tests/summary.rs`
- Modify: `src/lib.rs`, `src/ui.rs`, `tests/ui_render.rs`

**Interfaces:**
- Produces: public `ProviderSummary` fields `name`, `total`, `done`, `errors`, `average_tps`, `best_model`, `model_indices`.
- Produces: `pub fn summarize(results: &[ResultEntry]) -> Vec<ProviderSummary>`.
- Produces: `pub fn render_summary(frame, app, area, row_renderer)` where `row_renderer` is `impl Fn(&ResultEntry, f64) -> ratatui::widgets::Row`.
- `src/ui.rs` exposes `pub(crate) fn result_row(entry: &ResultEntry, max_tps: f64) -> Row<'_>` to the summary module and delegates `Screen::Summary` to `crate::summary::render_summary`.

- [ ] **Step 1: Write failing aggregation and rendering tests**

`tests/summary.rs` defines synthetic results only:

```rust
use provider_tui::{
    api::{ApiError, ModelMetrics},
    app::{ResultEntry, RunStatus},
    summary::summarize,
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
    let names: Vec<&str> = groups[0].model_indices.iter().map(|index| results[*index].model.as_str()).collect();
    assert_eq!(names, vec!["local-fast", "local-medium", "local-slow", "broken"]);
    assert_eq!(groups[1].name, "remote");
}

#[test]
fn equal_tps_falls_back_to_model_name() {
    let results = vec![
        result("local", "zeta", RunStatus::Done, 80),
        result("local", "alpha", RunStatus::Done, 80),
    ];
    let groups = summarize(&results);
    let names: Vec<&str> = groups[0].model_indices.iter().map(|index| results[*index].model.as_str()).collect();
    assert_eq!(names, vec!["alpha", "zeta"]);
}
```

Replace the old `summary_shows_provider_winners_and_overall_top_three` test in `tests/ui_render.rs` with:

```rust
#[test]
fn summary_contains_every_model_and_provider_statistics() {
    let mut app = base_app();
    for (provider, model, tokens) in [
        ("local", "local-fast", 160),
        ("local", "local-medium", 80),
        ("remote", "remote-best", 120),
        ("local", "local-slow", 40),
    ] {
        let mut row = ResultEntry::new(provider.into(), model.into());
        row.status = RunStatus::Done;
        row.metrics = ModelMetrics {
            total: Some(Duration::from_secs(4)),
            tokens,
            ..ModelMetrics::default()
        };
        app.results.push(row);
    }
    let mut broken = ResultEntry::new("local".into(), "broken-model".into());
    broken.status = RunStatus::Error;
    broken.error = Some(ApiError::InvalidResponse("test-only failure".into()));
    app.results.push(broken);
    app.screen = Screen::Summary;
    let text = render_text(&app, 120, 32);
    for expected in [
        "local-fast",
        "local-medium",
        "local-slow",
        "remote-best",
        "broken-model",
        "4 моделей",
        "✔ 3",
        "✖ 1",
        "23.3",
        "40.0 TPS",
    ] {
        assert!(text.contains(expected), "missing {expected:?}");
    }
    assert!(!text.contains("Топ 3 overall"));
}
```

Add this viewport test to `tests/ui_render.rs`:

```rust
#[test]
fn summary_cursor_remains_visible_beyond_the_viewport() {
    let mut app = base_app();
    for index in 0..20 {
        app.results.push(ResultEntry::new(
            "local".into(),
            format!("model-{index}"),
        ));
    }
    app.result_cursor = 19;
    app.screen = Screen::Summary;
    let text = render_text(&app, 120, 15);
    assert!(text.contains("model-19"));
    assert!(!text.contains("model-0"));
}
```

- [ ] **Step 2: Verify red**

Run: `cargo test --test summary && cargo test --test ui_render`
Expected: `summary` module is missing; the UI test fails because the old summary drops `local-slow`, `broken-model` and provider statistics.

- [ ] **Step 3: Implement pure grouping and grouped table**

`ProviderSummary` uses:

```rust
pub struct ProviderSummary {
    pub name: String,
    pub total: usize,
    pub done: usize,
    pub errors: usize,
    pub average_tps: Option<f64>,
    pub best_model: Option<(String, f64)>,
    pub model_indices: Vec<usize>,
}
```

`summarize` groups by provider using `BTreeMap`. Average uses successful results with a non-None TPS. Best uses the same set. Sorting uses status rank `Done=0`, `Running=1`, `Waiting=2`, `Error=3`, then TPS descending for Done, then model name ascending.

`render_summary` creates a fixed `Table` header `Provider, Model, Status, TTFT, Generation, Tokens, Reasoning, TPS, Speed`. Each provider header contains:

- provider name in a magenta bold cell;
- `total моделей · best <model>` in the Model cell;
- `✔ done · ✖ errors` in the Status cell;
- `avg <average>` in the TTFT cell when available;
- `best <tps>` in the TPS cell when available;
- `bottom_margin(1)`.

Every model row calls the supplied existing `result_row`; no metric formatting is duplicated. Model rows retain their original result index. The selected row uses a dark-gray background.

The renderer computes visible capacity from table height, finds the selected model's flattened position, sets offset to `max(app.scroll_offset as usize, cursor_offset)` and uses `skip(offset).take(visible)`. This keeps cursor navigation and manual PageUp/PageDown scrolling intact.

- [ ] **Step 4: Verify green**

Run: `cargo test --test summary && cargo test --test ui_render`
Expected: aggregation, full-list, provider-statistics and viewport tests pass.

- [ ] **Step 5: Run assay and commit**

Generate real coverage with `cargo llvm-cov --test summary --test ui_render --lcov --output-path lcov.info`. Run assay on `src/summary.rs,src/ui.rs,tests/summary.rs,tests/ui_render.rs`, threshold 10, duplication enabled and mutation `run` with the same test command.

```bash
git add src/lib.rs src/summary.rs src/ui.rs tests/summary.rs tests/ui_render.rs
git commit -m "feat(summary): show every model by provider"
```

---

### Task 3: Running animation, verification, docs and installation

**Files:**
- Modify: `src/ui.rs`, `src/motion.rs`, `README.md`
- Create: `tests/running_motion.rs`

**Interfaces:**
- Consumes: `motion::frame` from Task 1 and the grouped summary from Task 2.
- `result_row` may gain a private animation argument; public behavior of other statuses remains unchanged.

- [ ] **Step 1: Write failing running-state test**

`tests/running_motion.rs` contains:

```rust
use provider_tui::{
    app::{App, ResultEntry, RunOptions, RunStatus, Screen},
    config::Provider,
};
use ratatui::{backend::TestBackend, Terminal};
use std::{path::PathBuf, time::{Duration, Instant}};

fn running_app(elapsed: Duration) -> App {
    let mut app = App::new(
        vec![Provider {
            name: "local".into(),
            base_url: "http://127.0.0.1:8080/v1".into(),
            api_key: "test-only-key".into(),
        }],
        PathBuf::from("unused.json"),
        RunOptions::default(),
    );
    let mut row = ResultEntry::new("local".into(), "running-model".into());
    row.status = RunStatus::Running;
    app.results.push(row);
    app.screen = Screen::Running;
    app.run_started_at = Some(Instant::now() - elapsed);
    app
}

fn render_text(app: &App) -> String {
    let backend = TestBackend::new(110, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| provider_tui::ui::render(frame, app)).unwrap();
    terminal.backend().buffer().content().iter().map(|cell| cell.symbol()).collect()
}

#[test]
fn running_row_uses_time_based_spinner_frames() {
    for (elapsed, expected) in [(Duration::ZERO, "⠋"), (Duration::from_millis(100), "⠙")] {
        let app = running_app(elapsed);
        let text = render_text(&app);
        assert!(text.contains(expected), "missing spinner frame {expected}");
        assert!(text.contains("running-model"));
    }
}
```

No wall-clock sleep is allowed.

- [ ] **Step 2: Verify red**

Run: `cargo test --test running_motion`
Expected: current running rows show static `●`, so the spinner-frame assertions fail.

- [ ] **Step 3: Integrate animation without blocking**

In `render_results`, compute elapsed time from `app.run_started_at`, read `PROVIDER_TUI_REDUCED_MOTION` once per render and pass `motion::frame(elapsed, reduced)` only to Running rows. Other statuses use their existing icons. Summary rendering passes no animation.

Do not add a new timer, thread, dependency or animation to keyboard/summary actions. The existing 100 ms tick remains the only clock.

Update README with the full grouped summary and `PROVIDER_TUI_REDUCED_MOTION=1` documentation.

- [ ] **Step 4: Verify green and the complete suite**

Run: `cargo test --test running_motion && cargo test && cargo fmt --check && cargo clippy --all-targets -- -D warnings`
Expected: spinner tests and the entire suite pass with no warnings except the known Windows linker informational output.

- [ ] **Step 5: Run full quality gate and commit**

Generate full LCOV with `cargo llvm-cov --all-targets --lcov --output-path lcov.info`. Run assay on `src,tests`, threshold 10, real coverage, duplication enabled and mutation `run` with `cargo test`, maximum 25 sites. If the Windows mutator leaves a source mutation behind, restore correctness from the failing test and rerun the full suite before committing.

```bash
git add src/motion.rs src/summary.rs src/ui.rs tests README.md
git commit -m "feat(ui): animate running provider checks"
```

- [ ] **Step 6: Run real PTY smoke**

Use only loopback mocks: one provider returning at least four models with SSE and one returning the known `invalid_api_key` envelope. Observe the real binary:

- all four models and the error are present in Summary;
- provider totals, average and best TPS are visible;
- colors and running spinner are visible;
- PageUp/PageDown reach every model;
- Enter opens the correct error details;
- `q` exits with code 0 and restores the terminal.

Stop mocks and delete all throwaway scripts/configs after observation.

- [ ] **Step 7: Install and integrate**

After smoke passes, run `cargo install --path . --force` and copy the release binary over `C:/Users/rinat/.local/bin/provider-tui.exe`. Verify `provider-tui --version` and `--help`.

Merge `feat/full-provider-summary` into local `master` with `--ff-only` and run `cargo test` in `D:/Development/projects/Tests/Providers`. Preserve unrelated `gen.png`, `h.txt`, `r.json`, `whale.png` and `venv/`.

Check `git remote -v`. If no remote exists, report `push/PR blocked: no GitHub remote configured`; do not invent a repository or URL. If a remote is added later, push the branch and create the PR with the observed verification evidence.

---

## Final traceability

- All models and provider statistics: Task 2.
- Colors and grouped layout: Task 2.
- Reduced-motion running spinner: Tasks 1 and 3.
- Full deterministic checks, real TUI smoke, installation, merge and GitHub status: Task 3.
