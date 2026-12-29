<div align="center">

<img src="docs/screenshots/logo.png" alt="Provider TUI logo" width="110" />

# Provider TUI

**Benchmark OpenAI-compatible providers and models — TTFT, generation time, tokens, reasoning tokens and TPS — from a desktop GUI or a terminal.**

[![Platform](https://img.shields.io/badge/platform-Windows%20x64-informational?style=flat-square)](#build-from-source)
[![License](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024%20edition-orange?style=flat-square&logo=rust&logoColor=white)](https://doc.rust-lang.org/edition-guide/rust-2024/)
[![Qt](https://img.shields.io/badge/Qt-6.10-41CD52?style=flat-square&logo=qt&logoColor=white)](https://www.qt.io/)
[![Version](https://img.shields.io/badge/release-v0.2.1-brightgreen?style=flat-square)](https://github.com/z3r0xc/provider-tui/releases/latest)

**English** | [Русский](README.ru.md)

</div>

![Provider TUI banner](docs/screenshots/banner.png)

## What it is

Provider TUI checks the health and speed of any OpenAI-compatible API. Point it at one or more `base_url` + `api_key` pairs, and it discovers the available models and streams a short chat completion through each of them, measuring:

- **TTFT** — time to first token;
- **generation time** — total time minus TTFT;
- **tokens** and **reasoning tokens** (from the streamed `usage` block);
- **TPS** — output tokens per second.

Checks run through a **parallel round-robin queue** (one model per provider, then the next model per provider, and so on), bounded by a concurrency limit. Streaming uses SSE with a **plain non-streaming fallback** when the stream returns no chunks and no usage. Errors are reported per model (HTTP status, API error code, timeout, connection/TLS failures), with API keys redacted from server messages.

Two frontends share one core library:

| Frontend | Stack | Entry point |
|---|---|---|
| **Provider GUI** | QML / Qt Quick + CXX-Qt 0.10 | `provider-gui` |
| **Provider TUI** | ratatui + crossterm | `provider-tui` |

Both depend only on `provider-core`, which has no UI dependencies.

The desktop GUI (`provider-gui`) and the release archive are **Windows x64 only**. The core library and the terminal UI may build on other platforms, but they are not tested there.

## Screenshots

| Run | Providers |
|---|---|
| ![Run page](docs/screenshots/dashboard.png) | ![Providers page](docs/screenshots/providers.png) |

| History | Settings |
|---|---|
| ![History page](docs/screenshots/history.png) | ![Settings page](docs/screenshots/settings.png) |

![Demo](docs/screenshots/demo.gif)

## Features

### Desktop GUI (`provider-gui`)

- **Providers** — add, edit, delete and enable/disable providers; masked API key (`sk-abcde…wxyz`); brand icon matched from the base URL host (OpenAI, Anthropic, Google, Gemini, Meta, Mistral, Groq, Ollama, Hugging Face, DeepSeek, xAI, Qwen, Kimi, Zhipu, OpenRouter, MiniMax, Baidu, Tencent, ByteDance, Perplexity, or a generic server icon).
- **Run** — configure prompt, model filters, `max_tokens`, concurrency and timeout; start, cancel and save settings; live KPI cards (done/total, errors, pending, elapsed), progress bar, per-provider summary cards, results table grouped by provider, model details panel, and a TPS / TTFT bar chart. Each result row and the details panel show the model company icon (gpt → OpenAI, claude → Anthropic, glm → Zhipu, deepseek, qwen, llama → Meta, mistral, grok → xAI, kimi, minimax, groq, gemma, ernie → Baidu, hunyuan → Tencent, doubao → ByteDance, sonar → Perplexity, and more; unknown models get a generic CPU icon).
- **History** — every finished run is stored in the encrypted database; browse past runs, inspect details and charts, export a run to **JSON** or **CSV**, or delete it.
- **Settings** — default run options, encrypted database path, key-storage status (`keyring`, `keyfile`, `unavailable`) and one-click promotion of the key file into the OS keyring.
- **Storage** — providers (with API keys), run settings and history live in a single encrypted SQLite-backed file `~/.providertui/providertui.db` (override with `PROVIDER_TUI_DB`; TUI `--config PATH`). The file is encrypted with XChaCha20-Poly1305 in a `PTUIDB01` container and written atomically. The 32-byte master key is kept in the OS keyring (service `provider-tui`, account `db-key`); if the keyring is unavailable, it falls back to `~/.providertui/db.key` («файл ключа»). That file is not OS-protected and sits next to the database, so it only protects a copied database file. The Settings button «Перенести ключ в хранилище ОС» promotes the key file into the keyring and removes `db.key`.
- **Native window frame** — the window looks frameless but keeps the standard Windows caption styles; DWM applies the native minimize, maximize, restore and snap animations. A custom title bar sits on top, with a dark frame and square corners on Windows 11. No console window is created in any build (GUI subsystem); Qt messages and panics are written to `~/.providertui/logs/app.log`.
- Russian-language UI.

### Terminal UI (`provider-tui`)

- Fullscreen ratatui interface with **Providers**, **Running**, **Details** and **Summary** screens.
- Summary groups results by provider: model count, done/error counts, average TPS, best model and TPS; successful models sorted by TPS.
- Provider CRUD in the terminal; repeat a run with `r`; reduced-motion mode via `PROVIDER_TUI_REDUCED_MOTION=1`.
- Reads and writes the same encrypted database as the GUI (`~/.providertui/providertui.db`, or `--config PATH`).

### Core (`provider-core`)

- **Storage** — `EncryptedDb`: a single encrypted SQLite image (XChaCha20-Poly1305, `PTUIDB01` container, random 24-byte nonce, AAD `PTUIDB01`), atomic write via temp file + rename, `0600`/`0700` permissions on Unix. Master key resolution: OS keyring → `db.key` fallback; a new key is generated only when the database file does not exist yet. Writes are serialized by a per-process mutex.
- **Legacy import** — on the first open of the default database (no `PROVIDER_TUI_DB` override), the old plaintext files `~/.provider_tui.json`, `~/.provider_tui_settings.json`, `~/.provider_tui_history.jsonl` and old per-provider keyring entries are imported once and then deleted.
- **Config** — `Provider` validation (URL checks: `http`/`https`, no userinfo, query or fragment), masked keys, home expansion.
- **Secrets** — `SecretStore` abstraction: `KeyringStore`, in-memory store for tests; used for the master key and legacy per-provider keyring entries.
- **Runtime** — `RunState` discovers models, builds the round-robin queue, limits concurrency with a Tokio semaphore, and streams progress events. A generation counter and task aborts make cancellation safe: stale events are ignored.
- **API** — SSE parsing of `content` / `reasoning_content` deltas and `usage`; fallback to a plain request; secret redaction (`[REDACTED]`) in HTTP error bodies.
- **History & settings** — history records, JSON export, CSV export, saved run options.

## Install

### Windows (release build)

1. Download `provider-tui-setup-v0.2.1-windows-x64.exe` from the [latest release](https://github.com/z3r0xc/provider-tui/releases/latest) and run it.
2. Follow the wizard. The app installs per-user into `%LOCALAPPDATA%\Programs\Provider TUI` without administrator rights and creates a Start Menu shortcut (desktop shortcut is optional).
3. Launch **Provider TUI** from the Start Menu. To remove it, uninstall **Provider TUI** via Windows Settings → Apps.
4. Portable alternative: download `provider-gui-v0.2.1-windows-x64.zip`, unzip it anywhere and run `provider-gui.exe`.

No Qt installation and no console window are needed — Qt libraries, QML modules and the MSVC runtime are bundled in both the installer and the archive.

### CLI (TUI)

With a Rust toolchain installed:

```sh
cargo install --path crates/provider-tui
provider-tui
```

## Build from source

### Prerequisites

- **Rust 1.95+** (edition 2024);
- **Visual Studio 2022 Build Tools** with the MSVC toolchain;
- **Qt 6.10.3 MSVC x64** (e.g. `C:\Qt\6.10.3\msvc2022_64`);
- **CMake** and **Ninja** (used by `cxx-qt-build` / `qt-build-utils`).

### GUI build (Windows)

```powershell
$env:QMAKE = "C:\Qt\6.10.3\msvc2022_64\bin\qmake.exe"
cargo build --release -p provider-gui
```

To run a debug build, put Qt's `bin` directory on `PATH` first:

```powershell
$env:PATH = "C:\Qt\6.10.3\msvc2022_64\bin;" + $env:PATH
.\target\debug\provider-gui.exe
```

`scripts/build-release.ps1` builds the release directory (exe + Qt runtime deployed by `windeployqt --release --compiler-runtime`, with VC runtime DLLs and `opengl32sw.dll`), packs `dist/provider-gui-v0.2.1-windows-x64.zip` and, when Inno Setup 6 (`ISCC.exe`) is found (or passed via `-IsccPath`), compiles `scripts/provider-tui.iss` into `dist/provider-tui-setup-v0.2.1-windows-x64.exe`. The exe embeds the PE icon and `VERSIONINFO` (generated from `app.rc` / `build.rs`). `.github/workflows/ci.yml` runs tests, clippy and a release build; `.github/workflows/release.yml` runs on `v*` tags, builds the zip and installer and attaches both to the GitHub release with notes taken from `CHANGELOG.md`.

### Tests

```powershell
cargo test --workspace
```

GUI tests link against Qt, so `QMAKE` must be set and Qt's `bin` directory must be on `PATH` (optionally `QT_QPA_PLATFORM=offscreen` for headless runs).

## Usage

### GUI pages

| Page | What you do |
|---|---|
| **Провайдеры** (Providers) | Add/edit/remove OpenAI-compatible endpoints, toggle which ones participate in a run |
| **Проверка** (Run) | Tune prompt, filters, `max_tokens`, concurrency, timeout; start/cancel; watch metrics live; inspect a model and the TPS/TTFT chart |
| **История** (History) | Review saved runs, export JSON/CSV, delete runs |
| **Настройки** (Settings) | Default run options, encrypted database path, key-storage status and key promotion |

### TUI keys

| Key | Action |
|---|---|
| `↑` / `↓` | Move selection |
| `Space` | Toggle provider selection |
| `Enter` | Start run (Providers) / open details (results) |
| `a` / `e` / `d` | Add / edit / delete provider |
| `Tab` / `Shift+Tab` | Next / previous form field |
| `Ctrl+U` | Clear the active form field |
| `y` / `n` | Confirm / cancel provider deletion |
| `PageUp` / `PageDown` | Scroll Summary and Details |
| `r` | Repeat run (Summary) |
| `Esc` | Back / cancel running check |
| `q` / `Ctrl+C` | Quit |

### CLI flags (`provider-tui`)

| Flag | Default | Description |
|---|---|---|
| `--config <PATH>` (alias `--providers-file`) | `~/.providertui/providertui.db` | Encrypted provider database |
| `--provider <BASE_URL> <API_KEY>` | — | Add a provider; repeat for multiple providers |
| `--base-url <URL>` | — | Fallback base URL when the store and `--provider` supply no entries |
| `--api-key <KEY>` | `$PROVIDER_API_KEY` | Fallback API key |
| `--models <FILTER>...` | all models | Only check models matching at least one filter |
| `-p`, `--prompt <TEXT>` | Russian default prompt | Prompt sent for each model check |
| `--max-tokens <N>` | `128` | Maximum completion tokens per check |
| `-c`, `--concurrency <N>` | `3` | Maximum concurrent model checks |
| `-t`, `--timeout <SECONDS>` | `120` | Per-request timeout |

Run `provider-tui --help` for the built-in help.

### Environment variables

| Variable | Used by | Purpose |
|---|---|---|
| `PROVIDER_TUI_DB` | TUI, GUI | Override the encrypted database path (default `~/.providertui/providertui.db`). Also disables legacy import for that path. |
| `PROVIDER_TUI_KEYFILE_ONLY` | TUI, GUI | Set to `1` to skip the OS keyring and use the `db.key` key file (tests/QA) |
| `PROVIDER_API_KEY` | TUI | API key for `--base-url` when `--api-key` is omitted |
| `PROVIDER_TUI_REDUCED_MOTION` | TUI | Set to `1` to replace the running spinner with a static `●` |

`PROVIDER_TUI_CONFIG`, `PROVIDER_TUI_SETTINGS` and `PROVIDER_TUI_HISTORY` are no longer active overrides: the corresponding legacy files are only used as import sources on the first open of the default database.

### Data locations

| Path | Contents |
|---|---|
| `~/.providertui/providertui.db` | Encrypted SQLite database: providers with API keys, saved run options, history. Container: `PTUIDB01` magic + 24-byte nonce + XChaCha20-Poly1305 ciphertext of the SQLite image. |
| `~/.providertui/db.key` | Base64 master key fallback when the OS keyring is unavailable («файл ключа»). Stored next to the database, not OS-protected; it only protects a copied database file. Removed after promotion to the keyring. |
| `~/.providertui/logs/app.log` | GUI log: Qt messages and panic output; rotated to `app.log.1` when it grows past the size limit. |
| `~/.provider_tui.json`, `~/.provider_tui_settings.json`, `~/.provider_tui_history.jsonl` | Legacy plaintext files. Imported only on the first open of the default database (no `PROVIDER_TUI_DB` override), then deleted. Old per-provider keyring entries are migrated the same way. |

`~` is expanded to the user's home directory.

**Concurrency limitation:** writes are serialized by a process-local mutex, not a cross-process lock. Concurrent GUI + TUI writes are last-writer-wins, but the database file is never corrupted (each write is decrypt → mutate → encrypt → atomic rename).

## Architecture

```
provider-tui/
├── Cargo.toml                  workspace (resolver 3, edition 2024)
├── crates/
│   ├── provider-core/          api, config, storage, run, summary, settings, history, secrets
│   ├── provider-tui/           ratatui + crossterm TUI
│   └── provider-gui/           QML + CXX-Qt 0.10
│       ├── src/bridge.rs       Rust ↔ QML bridge (properties, invokables)
│       ├── src/window_icon.cpp window icon + native frame helper
│       ├── qml/                main.qml, pages/, components/, Theme.qml
│       ├── assets/             icon.ico, icon.svg, icons/*.svg
│       └── app.rc              PE icon + VERSIONINFO
├── scripts/
│   ├── build-release.ps1       Windows release packaging
│   └── provider-tui.iss        Inno Setup installer script
├── .github/workflows/          ci.yml, release.yml
└── docs/
    ├── DESIGN.md               GUI design system
    ├── design/                 reference images, icon.svg
    ├── specs/                  implementation specs and bridge contract
    ├── research/               CXX-Qt/QML notes
    └── screenshots/            README images
```

### Core modules

| Module | Responsibility |
|---|---|
| `storage` | `EncryptedDb`: encrypted SQLite container, key resolution (keyring/keyfile), legacy import, per-process mutex, atomic writes |
| `config` | `Provider`, validation, URL checks, home expansion |
| `api` | HTTP client, model discovery, SSE streaming test with plain fallback, metrics, redacted errors |
| `run` | `RunState`: discovery, round-robin queue, semaphore, progress events, cancellation |
| `summary` | Per-provider aggregation and ordering (done by TPS, then running/waiting/error) |
| `settings` | `SavedOptions` |
| `history` | `HistoryRecord`, JSON and CSV export |
| `secrets` | `SecretStore` trait, `KeyringStore`, in-memory test store |

### Bridge contract (GUI)

`Backend` (a CXX-Qt QObject in `crates/provider-gui/src/bridge.rs`) exposes read-only properties — `providers`, `results`, `summary`, `history`, `settings`, `running`, `finished`, counters, `elapsedMs`, `statusMessage`, `errorMessage`, `keyringMode`, `dbPath`, `keyLocation` — and invokables: `reload`, `addProvider`, `updateProvider`, `deleteProvider`, `toggleProvider`, `selectAllProviders`, `saveSettings`, `startRun`, `cancelRun`, `refreshHistory`, `deleteHistory`, `exportHistoryJson`, `exportHistoryCsv`, `promoteKeysToKeyring`. Tokio tasks post events to the Qt thread via `qt_thread.queue(...)`; `RunState::apply` drops events from cancelled generations.

See [`docs/DESIGN.md`](docs/DESIGN.md) for the visual system and [`docs/specs/`](docs/specs/) for the full contracts.

### Data flow

```mermaid
flowchart LR
    UI["GUI (QML) / TUI (ratatui)"] -->|RunOptions + selected providers| RS["provider-core::run::RunState"]
    RS -->|GET /models| API["OpenAI-compatible API"]
    RS -->|POST /chat/completions stream| API
    API -->|SSE chunks, usage, errors| RS
    RS -->|ApiEvent: ModelsLoaded, ModelStarted, ModelChunk, ModelFinished| UI
    UI -->|history record| H["EncryptedDb ~/.providertui/providertui.db"]
    UI -->|providers, settings| S["EncryptedDb ~/.providertui/providertui.db"]
```

## Security notes

- API keys are masked in the UI and never embedded in the binary.
- Server error messages are scrubbed of the API key and of `Authorization:` / `Bearer ` values before display.
- All providers, API keys, settings and history are stored in one XChaCha20-Poly1305-encrypted database file. The master key is kept in the OS keyring (service `provider-tui`, account `db-key`) when available. If the keyring is unavailable, the key falls back to `~/.providertui/db.key` — shown in Settings as «Файл ключа»; this file is not OS-protected and only protects a copied database file. The Settings button «Перенести ключ в хранилище ОС» moves the key into the keyring and deletes `db.key`.
- The database file never contains plaintext API keys or prompts.
- History exports (JSON/CSV) are explicit user-chosen files and contain run options and results only, no API keys.
- On Unix the database directory is written with mode `0700` and files with `0600`.

## License

[MIT](LICENSE)

## Acknowledgements

- [Qt](https://www.qt.io/) and [CXX-Qt](https://github.com/KDAB/cxx-qt) for the GUI stack.
- [ratatui](https://ratatui.rs/) and [crossterm](https://github.com/crossterm-rs/crossterm) for the terminal UI.
- UI icons from [Lucide](https://lucide.dev/) (ISC); brand icons from [Simple Icons](https://simpleicons.org/) (CC0) and LobeHub icons (MIT).
