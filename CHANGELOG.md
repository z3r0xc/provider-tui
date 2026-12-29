# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.1] - 2026-12-29

### Added
- Windows setup installer `provider-tui-setup-v0.2.1-windows-x64.exe` (Inno Setup 6): per-user installation into `%LOCALAPPDATA%\Programs\Provider TUI` without administrator rights, Start Menu shortcut, optional desktop shortcut, post-install launch and a standard uninstaller available in «Приложения и возможности».
- `scripts/provider-tui.iss` installer script; `scripts/build-release.ps1` finds Inno Setup (`ISCC.exe`) automatically or accepts `-IsccPath` and builds the setup next to the portable zip.
- Release workflow installs Inno Setup and attaches both the portable zip and the setup installer to GitHub releases and workflow artifacts.

### Changed
- Portable archive is unchanged and remains available as an alternative to the installer.

## [0.2.0] - 2026-12-29

### Added
- Core library (`provider-core`) for OpenAI-compatible provider config storage, health checks, model listing, history and settings.
- Encrypted single-file storage: one SQLite-backed database at `~/.providertui/providertui.db` (override with `PROVIDER_TUI_DB`; TUI `--config PATH`) holding providers with API keys, settings and history. The database image is encrypted with XChaCha20-Poly1305 in a `PTUIDB01` container and written atomically via temp file + rename.
- Master key stored in the OS keyring (service `provider-tui`, account `db-key`), with an honest fallback to the `~/.providertui/db.key` key file when the keyring is unavailable. The Settings button «Перенести ключ в хранилище ОС» promotes the key file into the keyring and deletes `db.key`; `keyringMode` reports `keyring`, `keyfile` or `unavailable`.
- One-time automatic migration of legacy plaintext files (`~/.provider_tui.json`, `~/.provider_tui_settings.json`, `~/.provider_tui_history.jsonl`) and old per-provider keyring entries into the default database on first open (when `PROVIDER_TUI_DB` is not set), followed by deletion of the legacy files.
- Model company icons in the results table and details panel (gpt → OpenAI, claude → Anthropic, glm → Zhipu, deepseek, qwen, llama → Meta, mistral, grok → xAI, kimi, minimax, groq, gemma, ernie → Baidu, hunyuan → Tencent, doubao → ByteDance, sonar → Perplexity, and more; unknown models get a generic CPU icon).
- New brand icons: MiniMax, Baidu, Tencent, ByteDance and Perplexity (Simple Icons, CC0; UI icons from Lucide, ISC).
- Native frameless-looking Windows window: standard caption styles with DWM provide native minimize/maximize/restore animations and Aero Snap, with a custom title bar, dark frame and square corners on Windows 11 (`DWMWA_WINDOW_CORNER_PREFERENCE`).
- Qt message handler and panic logging to `~/.providertui/logs/app.log` (with `app.log.1` rotation).
- Windows release executable without a console window (GUI subsystem in every build), with embedded PE icon and `VERSIONINFO` (`app.rc` / `build.rs`).
- CI and release GitHub Actions workflows (`.github/workflows/ci.yml`, `.github/workflows/release.yml` for `v*` tags) and a local Windows release packaging script (`scripts/build-release.ps1`), producing `provider-gui-v0.2.0-windows-x64.zip` with `windeployqt --release --compiler-runtime`, MSVC runtime DLLs and `opengl32sw.dll`.
- Fullscreen terminal UI (`provider-tui`) with animated provider checks, complete model summary and keyboard navigation.
- QML GUI (`provider-gui`) with providers management, run screen, history with export, settings, encrypted storage, charts, animations and brand icons, localized in Russian.
- Automated tests for the core library, encrypted storage, TUI app state, and GUI bridge/conversion logic.

### Changed
- Workspace split into `provider-core`, `provider-tui` and `provider-gui`.
- Storage format changed versus 0.1.0: the three plaintext JSON/JSONL files and per-provider keyring entries are replaced by the single encrypted SQLite database; `PROVIDER_TUI_CONFIG`, `PROVIDER_TUI_SETTINGS` and `PROVIDER_TUI_HISTORY` are no longer active overrides (legacy import sources only), and CLI `--config` now points to the database path (`--providers-file` kept as an alias).
- History exports (JSON/CSV) remain explicit user-chosen files; runs are stored in the encrypted database instead of a JSONL file.

## [0.1.0] - 2026-11-08

### Added
- Initial internal baseline: provider configuration storage and native Rust provider dashboard.

[0.2.1]: https://github.com/z3r0xc/provider-tui/releases/tag/v0.2.1
[0.2.0]: https://github.com/z3r0xc/provider-tui/releases/tag/v0.2.0
[0.1.0]: https://github.com/z3r0xc/provider-tui/releases/tag/v0.1.0

