# provider-tui

Проверка OpenAI-совместимых провайдеров: TUI (ratatui/crossterm) и GUI (QML + CXX-Qt) поверх общей библиотеки `provider-core`.

## Структура workspace

```
provider-tui/
├── Cargo.toml                 workspace (resolver 3, edition 2024)
├── crates/provider-core/      api, config, run, summary, settings, history, secrets — без UI-зависимостей
├── crates/provider-tui/       полноэкранный TUI поверх provider-core
└── crates/provider-gui/       QML + CXX-Qt 0.10 (модуль ProviderTui 1.0), бинарник provider-gui
```

`provider-tui` и `provider-gui` зависят только от `provider-core`. `provider-core` не зависит от ratatui/crossterm/Qt.

## TUI

Сборка и установка:

```
cargo install --path crates/provider-tui
```

Запуск:

```
provider-tui
```

`--help` — все флаги (`--config`, `--provider BASE_URL API_KEY`, `--base-url`, `--api-key`, `--models`, `-p/--prompt`, `--max-tokens`, `-c/--concurrency`, `-t/--timeout`). Существующие `~/.provider_tui.json` поддерживаются.

### Клавиши

- Up/Down: навигация
- Space: выбрать провайдера
- Enter: запустить проверку или открыть детали
- PageUp/PageDown: прокрутка «Сводки» и «Подробностей»
- a/e/d: добавить, изменить или удалить провайдера
- Esc: назад
- r: повторить запуск
- q или Ctrl+C: выход

### Сводка

Сводка группирует проверенные модели по провайдерам. В заголовке провайдера — число моделей, число завершённых и ошибочных проверок, средний TPS и лучшая модель с TPS. Строки моделей показывают статус, TTFT, время генерации, число токенов и токенов рассуждения, TPS и относительную скорость. Успешные модели отсортированы по убыванию TPS; цвета различают провайдеров и статусы.

Up/Down — выбор модели, PageUp/PageDown — прокрутка всех групп. Enter открывает выбранный результат, включая текст ошибки.

### Уменьшенное движение

Строки в статусе «Выполнение» показывают спиннер на базовом тике UI 100 мс. Переменная окружения `PROVIDER_TUI_REDUCED_MOTION=1` заменяет спиннер статическим `●`. Сводка и клавиатурная навигация статичны.

## GUI

### Требования

- Qt 6.10 MSVC x64 (например, `C:\Qt\6.10.3\msvc2022_64`)
- MSVC toolchain (Rust `x86_64-pc-windows-msvc`)

### Сборка (Windows)

```
set QMAKE=C:\Qt\6.10.3\msvc2022_64\bin\qmake.exe
cargo build -p provider-gui
```

`build.rs` сам собирает все `crates/provider-gui/qml/**/*.qml` в QML-модуль `ProviderTui` 1.0 и компилирует `src/bridge.rs`; новые QML-файлы правок в `build.rs` не требуют.

### Запуск (Windows)

Для запуска `target\debug\provider-gui.exe` нужны DLL Qt в `PATH` (в PowerShell):

```powershell
$env:PATH = "C:\Qt\6.10.3\msvc2022_64\bin;" + $env:PATH
.\target\debug\provider-gui.exe
```

Для переносимого каталога развёртывания — `windeployqt`:

```
C:\Qt\6.10.3\msvc2022_64\bin\windeployqt.exe --qmldir crates\provider-gui\qml target\debug\provider-gui.exe
```

### Экраны

- **Провайдеры** — список, добавление/редактирование/удаление, маскированный ключ, выбор провайдеров для проверки.
- **Проверка** — параметры запуска (prompt, max_tokens, concurrency, timeout, фильтры моделей), кнопки «Сохранить»/«Запустить»/«Отменить», прогресс, сводка по провайдерам, таблица результатов, детали модели, диаграммы TPS/TTFT.
- **История** — прошлые запуски, детали, экспорт JSON/CSV, удаление.
- **Настройки** — параметры запуска по умолчанию, статус keyring и пути к файлам, перенос ключей в хранилище ОС.

## Хранение данных

- `~/.provider_tui.json` — провайдеры `[{"name","base_url","api_key"}]`. TUI хранит ключи в JSON как есть; GUI сохраняет провайдеров через `ProviderStore` (см. ниже) и пишет в JSON пустые `api_key`.
- Системное хранилище ключей (keyring, Windows Credential Manager, сервис `provider-tui`) — GUI использует `ProviderStore::keyring`; при недоступности записи ключ сохраняется в JSON открытым текстом (fallback), ничего не теряется.
- `~/.provider_tui_settings.json` — сохранённые параметры запуска (`SavedOptions`: `filters`, `prompt`, `max_tokens`, `concurrency`, `timeout_secs`), GUI.
- `~/.provider_tui_history.jsonl` — история запусков (JSON-строка на запись: `id`, `started_at_ms`, `duration_ms`, `options`, `results`), GUI.

Переменные окружения для переопределения путей (TUI и GUI): `PROVIDER_TUI_CONFIG`, `PROVIDER_TUI_SETTINGS`, `PROVIDER_TUI_HISTORY`. Для прямого CLI-провайдера TUI также читает `PROVIDER_API_KEY`.

## Тесты

```
cargo test -p provider-core -p provider-tui
```

GUI-тесты линкуются с Qt, поэтому нужны Qt DLL в `PATH` и offscreen-платформа (PowerShell):

```powershell
$env:PATH = "C:\Qt\6.10.3\msvc2022_64\bin;" + $env:PATH
$env:QT_QPA_PLATFORM = "offscreen"
cargo test -p provider-gui
```

Полный прогон `cargo test --workspace` требует `QMAKE` и Qt в `PATH`.

## Безопасность

- API-ключи маскируются в UI (`Provider::masked_key`); в бинарник ключ не вшивается.
- GUI хранит ключи в системном хранилище ОС (keyring, сервис `provider-tui`), когда оно доступно; если запись в keyring не удалась, ключи сохраняются в JSON открытым текстом (fallback), а при загрузке при недоступном keyring показывается ошибка.
- TUI остаётся plaintext-совместимым и читает/пишет `~/.provider_tui.json` с ключами.
- Файлы экспорта истории (JSON/CSV) содержат только результаты проверок и параметры запуска — без API-ключей.
- HTTP 401 означает, что провайдер отклонил ключ; измените его на экране провайдеров.
