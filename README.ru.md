<div align="center">

<img src="docs/screenshots/logo.png" alt="Логотип Provider TUI" width="110" />

# Provider TUI

**Проверка OpenAI-совместимых провайдеров и моделей — TTFT, время генерации, токены, токены рассуждения и TPS — в настольном GUI и в терминале.**

[![Platform](https://img.shields.io/badge/platform-Windows%20x64-informational?style=flat-square)](#сборка-из-исходников)
[![License](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2024%20edition-orange?style=flat-square&logo=rust&logoColor=white)](https://doc.rust-lang.org/edition-guide/rust-2024/)
[![Qt](https://img.shields.io/badge/Qt-6.10-41CD52?style=flat-square&logo=qt&logoColor=white)](https://www.qt.io/)
[![Version](https://img.shields.io/badge/release-v0.2.1-brightgreen?style=flat-square)](https://github.com/z3r0xc/provider-tui/releases/latest)

[English](README.md) | **Русский**

</div>

![Баннер Provider TUI](docs/screenshots/banner.png)

## Что это

Provider TUI проверяет доступность и скорость любого OpenAI-совместимого API. Укажите одну или несколько пар `base_url` + `api_key` — программа получит список доступных моделей и отправит в каждую короткий чат-запрос в потоковом режиме, замерив:

- **TTFT** — время до первого токена;
- **время генерации** — общее время минус TTFT;
- **токены** и **токены рассуждения** (из блока `usage` в потоке);
- **TPS** — выходных токенов в секунду.

Проверки идут через **параллельную очередь round-robin** (сначала первая модель каждого провайдера, затем вторая и т. д.) с ограничением параллельности. Поток читается как SSE, а если поток не вернул ни чанков, ни `usage`, выполняется **обычный запрос без стриминга**. Ошибки показываются по каждой модели (HTTP-статус, код ошибки API, таймаут, ошибки соединения/TLS), причём API-ключи вырезаются из ответов сервера.

Два интерфейса используют одно общее ядро:

| Интерфейс | Стек | Бинарник |
|---|---|---|
| **Provider GUI** | QML / Qt Quick + CXX-Qt 0.10 | `provider-gui` |
| **Provider TUI** | ratatui + crossterm | `provider-tui` |

Оба зависят только от `provider-core`, у которого нет UI-зависимостей.

Настольный GUI (`provider-gui`) и релизный архив распространяются **только для Windows x64**. Ядро и терминальный интерфейс могут собраться на других платформах, но там не тестируются.

## Скриншоты

| Проверка | Провайдеры |
|---|---|
| ![Экран «Проверка»](docs/screenshots/dashboard.png) | ![Экран «Провайдеры»](docs/screenshots/providers.png) |

| История | Настройки |
|---|---|
| ![Экран «История»](docs/screenshots/history.png) | ![Экран «Настройки»](docs/screenshots/settings.png) |

![Демонстрация](docs/screenshots/demo.gif)

## Возможности

### Настольный GUI (`provider-gui`)

- **Провайдеры** — добавление, редактирование, удаление и включение/отключение провайдеров; маскированный API-ключ (`sk-abcde…wxyz`); иконка бренда по хосту `base_url` (OpenAI, Anthropic, Google, Gemini, Meta, Mistral, Groq, Ollama, Hugging Face, DeepSeek, xAI, Qwen, Kimi, Zhipu, OpenRouter, MiniMax, Baidu, Tencent, ByteDance, Perplexity или общая иконка сервера).
- **Проверка** — промпт, фильтры моделей, `max_tokens`, параллельность и таймаут; запуск, отмена и сохранение настроек; KPI-карточки (готово/всего, ошибки, в очереди, время), полоса прогресса, карточки провайдеров, таблица результатов по провайдерам, панель деталей модели и диаграмма TPS / TTFT. В строке результата и в панели деталей показывается иконка компании-разработчика модели (gpt → OpenAI, claude → Anthropic, glm → Zhipu, deepseek, qwen, llama → Meta, mistral, grok → xAI, kimi, minimax, groq, gemma, ernie → Baidu, hunyuan → Tencent, doubao → ByteDance, sonar → Perplexity и др.; для неизвестных моделей — общая иконка процессора).
- **История** — каждый завершённый запуск хранится в зашифрованной базе; просмотр прошлых запусков, детали и диаграммы, экспорт запуска в **JSON** или **CSV**, удаление.
- **Настройки** — параметры запуска по умолчанию, путь к зашифрованной базе, статус хранения ключа (`keyring`, `keyfile`, `unavailable`) и перенос файла ключа в хранилище ОС одной кнопкой.
- **Хранилище** — провайдеры (вместе с API-ключами), настройки запуска и история лежат в одном зашифрованном SQLite-файле `~/.providertui/providertui.db` (переопределяется через `PROVIDER_TUI_DB`; в TUI — `--config PATH`). Файл зашифрован XChaCha20-Poly1305 в контейнере `PTUIDB01` и записывается атомарно. 32-байтный мастер-ключ хранится в системном хранилище ОС (сервис `provider-tui`, аккаунт `db-key`); если хранилище недоступно, ключ сохраняется в `~/.providertui/db.key` («файл ключа»). Этот файл не защищён ОС и лежит рядом с базой, поэтому защищает только скопированный файл базы. Кнопка «Перенести ключ в хранилище ОС» на странице «Настройки» переносит ключ в хранилище ОС и удаляет `db.key`.
- **Нативная рамка окна** — окно выглядит без рамки, но сохраняет стандартные стили заголовка Windows; DWM применяет штатные анимации сворачивания, разворачивания, восстановления и прилипания. Сверху — собственный заголовок окна, тёмная рамка и квадратные углы в Windows 11. Консольное окно не создаётся ни в одной сборке (GUI-подсистема); сообщения Qt и паники пишутся в `~/.providertui/logs/app.log`.
- Интерфейс на русском языке.

### Терминальный интерфейс (`provider-tui`)

- Полноэкранный интерфейс на ratatui с экранами **Провайдеры**, **Выполнение**, **Подробности** и **Сводка**.
- Сводка группирует результаты по провайдерам: число моделей, число завершённых и ошибочных проверок, средний TPS, лучшая модель и её TPS; успешные модели отсортированы по убыванию TPS.
- Добавление, изменение и удаление провайдеров прямо в терминале; повтор запуска клавишей `r`; режим уменьшенного движения через `PROVIDER_TUI_REDUCED_MOTION=1`.
- Читает и записывает ту же зашифрованную базу, что и GUI (`~/.providertui/providertui.db` или `--config PATH`).

### Ядро (`provider-core`)

- **Хранилище** — `EncryptedDb`: один зашифрованный образ SQLite (XChaCha20-Poly1305, контейнер `PTUIDB01`, случайный 24-байтный nonce, AAD `PTUIDB01`), атомарная запись через временный файл и переименование, права `0600`/`0700` в Unix. Поиск мастер-ключа: системное хранилище ОС → запасной `db.key`; новый ключ создаётся только если файла базы ещё нет. Записи сериализуются мьютексом на процесс.
- **Импорт старых данных** — при первом открытии базы по умолчанию (без `PROVIDER_TUI_DB`) старые открытые файлы `~/.provider_tui.json`, `~/.provider_tui_settings.json`, `~/.provider_tui_history.jsonl` и старые записи хранилища ОС по провайдерам импортируются один раз и затем удаляются.
- **Конфигурация** — валидация `Provider` (проверка URL: `http`/`https`, без userinfo, query и fragment), маскирование ключей, раскрытие `~`.
- **Секреты** — абстракция `SecretStore`: `KeyringStore`, хранилище в памяти для тестов; используется для мастер-ключа и старых записей хранилища ОС по провайдерам.
- **Среда выполнения** — `RunState` получает список моделей, строит очередь round-robin, ограничивает параллельность семафором Tokio и отправляет события прогресса. Счётчик поколений и отмена задач делают отмену безопасной: устаревшие события игнорируются.
- **API** — разбор SSE для дельт `content` / `reasoning_content` и `usage`; запасной обычный запрос; вырезание секретов (`[REDACTED]`) из тел HTTP-ошибок.
- **История и настройки** — записи истории, экспорт JSON и CSV, сохранённые параметры запуска.

## Установка

### Windows (готовый релиз)

1. Скачайте `provider-tui-setup-v0.2.1-windows-x64.exe` со страницы [последнего релиза](https://github.com/z3r0xc/provider-tui/releases/latest) и запустите установщик.
2. Пройдите мастер установки. Приложение ставится для текущего пользователя в `%LOCALAPPDATA%\Programs\Provider TUI` без прав администратора и создаёт ярлык в меню «Пуск» (ярлык на рабочем столе — по желанию).
3. Запустите **Provider TUI** из меню «Пуск». Удаление — через «Параметры Windows → Приложения» (установщик создаёт штатный деинсталлятор).
4. Портативный вариант: скачайте `provider-gui-v0.2.1-windows-x64.zip`, распакуйте в любую папку и запустите `provider-gui.exe`.

Qt и консольное окно не нужны — библиотеки Qt, QML-модули и рантайм MSVC уже включены и в установщик, и в архив.

### CLI (TUI)

При установленном Rust:

```sh
cargo install --path crates/provider-tui
provider-tui
```

## Сборка из исходников

### Требования

- **Rust 1.95+** (edition 2024);
- **Visual Studio 2022 Build Tools** с тулчейном MSVC;
- **Qt 6.10.3 MSVC x64** (например, `C:\Qt\6.10.3\msvc2022_64`);
- **CMake** и **Ninja** (используются `cxx-qt-build` / `qt-build-utils`).

### Сборка GUI (Windows)

```powershell
$env:QMAKE = "C:\Qt\6.10.3\msvc2022_64\bin\qmake.exe"
cargo build --release -p provider-gui
```

Для запуска debug-сборки добавьте `bin` Qt в `PATH`:

```powershell
$env:PATH = "C:\Qt\6.10.3\msvc2022_64\bin;" + $env:PATH
.\target\debug\provider-gui.exe
```

`scripts/build-release.ps1` собирает каталог релиза (exe + рантайм Qt, развёрнутый `windeployqt --release --compiler-runtime`, с DLL рантайма MSVC и `opengl32sw.dll`), упаковывает `dist/provider-gui-v0.2.1-windows-x64.zip` и, если найден Inno Setup 6 (`ISCC.exe`) или передан `-IsccPath`, компилирует `scripts/provider-tui.iss` в `dist/provider-tui-setup-v0.2.1-windows-x64.exe`. В exe встроены PE-иконка и `VERSIONINFO` (генерируются из `app.rc` / `build.rs`). `.github/workflows/ci.yml` запускает тесты, clippy и релизную сборку; `.github/workflows/release.yml` срабатывает на теги `v*`, собирает zip и установщик и прикрепляет оба файла к GitHub-релизу с описанием из `CHANGELOG.md`.

### Тесты

```powershell
cargo test --workspace
```

GUI-тесты линкуются с Qt, поэтому нужны `QMAKE` и `bin` Qt в `PATH` (для запуска без экрана можно задать `QT_QPA_PLATFORM=offscreen`).

## Использование

### Экраны GUI

| Экран | Что можно сделать |
|---|---|
| **Провайдеры** | Добавить/изменить/удалить OpenAI-совместимые адреса, выбрать, какие из них участвуют в проверке |
| **Проверка** | Настроить промпт, фильтры, `max_tokens`, параллельность и таймаут; запустить или отменить проверку; наблюдать метрики в реальном времени; открыть детали модели и диаграмму TPS/TTFT |
| **История** | Просмотреть сохранённые запуски, экспортировать JSON/CSV, удалить запуск |
| **Настройки** | Параметры запуска по умолчанию, путь к зашифрованной базе, статус хранения ключа и его перенос в хранилище ОС |

### Клавиши TUI

| Клавиша | Действие |
|---|---|
| `↑` / `↓` | Перемещение по списку |
| `Space` | Выбрать/снять провайдера |
| `Enter` | Запустить проверку (Провайдеры) / открыть подробности (результаты) |
| `a` / `e` / `d` | Добавить / изменить / удалить провайдера |
| `Tab` / `Shift+Tab` | Следующее / предыдущее поле формы |
| `Ctrl+U` | Очистить активное поле формы |
| `y` / `n` | Подтвердить / отменить удаление провайдера |
| `PageUp` / `PageDown` | Прокрутка «Сводки» и «Подробностей» |
| `r` | Повторить запуск (Сводка) |
| `Esc` | Назад / отменить выполняющуюся проверку |
| `q` / `Ctrl+C` | Выход |

### Флаги CLI (`provider-tui`)

| Флаг | По умолчанию | Описание |
|---|---|---|
| `--config <PATH>` (алиас `--providers-file`) | `~/.providertui/providertui.db` | Зашифрованная база провайдеров |
| `--provider <BASE_URL> <API_KEY>` | — | Добавить провайдера; можно указать несколько раз |
| `--base-url <URL>` | — | Запасной base URL, если в хранилище и `--provider` нет записей |
| `--api-key <KEY>` | `$PROVIDER_API_KEY` | Запасной API-ключ |
| `--models <FILTER>...` | все модели | Проверять только модели, подходящие хотя бы под один фильтр |
| `-p`, `--prompt <TEXT>` | русский промпт по умолчанию | Промпт для проверки каждой модели |
| `--max-tokens <N>` | `128` | Максимум токенов завершения на проверку |
| `-c`, `--concurrency <N>` | `3` | Максимум одновременных проверок моделей |
| `-t`, `--timeout <SECONDS>` | `120` | Таймаут одного запроса |

Полный список — `provider-tui --help`.

### Переменные окружения

| Переменная | Где используется | Назначение |
|---|---|---|
| `PROVIDER_TUI_DB` | TUI, GUI | Путь к зашифрованной базе (по умолчанию `~/.providertui/providertui.db`). Для этого пути также отключается импорт старых данных. |
| `PROVIDER_TUI_KEYFILE_ONLY` | TUI, GUI | `1` — не обращаться к хранилищу ОС и использовать файл ключа `db.key` (тесты/QA) |
| `PROVIDER_API_KEY` | TUI | API-ключ для `--base-url`, если `--api-key` не задан |
| `PROVIDER_TUI_REDUCED_MOTION` | TUI | `1` — заменить спиннер выполнения статическим `●` |

`PROVIDER_TUI_CONFIG`, `PROVIDER_TUI_SETTINGS` и `PROVIDER_TUI_HISTORY` больше не переопределяют активное хранилище: соответствующие старые файлы используются только как источник импорта при первом открытии базы по умолчанию.

### Где хранятся данные

| Путь | Содержимое |
|---|---|
| `~/.providertui/providertui.db` | Зашифрованная база SQLite: провайдеры с API-ключами, сохранённые параметры запуска, история. Контейнер: `PTUIDB01` + 24-байтный nonce + шифротекст XChaCha20-Poly1305 от образа SQLite. |
| `~/.providertui/db.key` | Запасной мастер-ключ в base64, если хранилище ОС недоступно («файл ключа»). Лежит рядом с базой и не защищён ОС — защищает только скопированный файл базы. Удаляется после переноса в хранилище ОС. |
| `~/.providertui/logs/app.log` | Лог GUI: сообщения Qt и текст паник; при превышении размера ротируется в `app.log.1`. |
| `~/.provider_tui.json`, `~/.provider_tui_settings.json`, `~/.provider_tui_history.jsonl` | Старые открытые файлы. Импортируются только при первом открытии базы по умолчанию (без `PROVIDER_TUI_DB`), затем удаляются. Старые записи хранилища ОС по провайдерам переносятся так же. |

`~` раскрывается в домашний каталог пользователя.

**Ограничение параллельной записи:** записи сериализуются мьютексом внутри процесса, а не межпроцессной блокировкой. При одновременной записи из GUI и TUI побеждает последняя запись, но файл базы не повреждается (каждая запись — расшифровка → изменение → шифрование → атомарное переименование).

## Архитектура

```
provider-tui/
├── Cargo.toml                  workspace (resolver 3, edition 2024)
├── crates/
│   ├── provider-core/          api, config, storage, run, summary, settings, history, secrets
│   ├── provider-tui/           ratatui + crossterm TUI
│   └── provider-gui/           QML + CXX-Qt 0.10
│       ├── src/bridge.rs       мост Rust ↔ QML (свойства, invokables)
│       ├── src/window_icon.cpp иконка окна и нативная рамка
│       ├── qml/                main.qml, pages/, components/, Theme.qml
│       ├── assets/             icon.ico, icon.svg, icons/*.svg
│       └── app.rc              PE-иконка и VERSIONINFO
├── scripts/
│   ├── build-release.ps1       упаковка релиза Windows
│   └── provider-tui.iss        скрипт установщика Inno Setup
├── .github/workflows/          ci.yml, release.yml
└── docs/
    ├── DESIGN.md               дизайн-система GUI
    ├── design/                 референсы, icon.svg
    ├── specs/                  спецификации и контракт моста
    ├── research/               заметки по CXX-Qt/QML
    └── screenshots/            изображения для README
```

### Модули ядра

| Модуль | Назначение |
|---|---|
| `storage` | `EncryptedDb`: зашифрованный контейнер SQLite, поиск ключа (keyring/keyfile), импорт старых данных, мьютекс на процесс, атомарная запись |
| `config` | `Provider`, валидация, проверка URL, раскрытие `~` |
| `api` | HTTP-клиент, список моделей, проверка через SSE с запасным обычным запросом, метрики, ошибки без секретов |
| `run` | `RunState`: получение моделей, очередь round-robin, семафор, события прогресса, отмена |
| `summary` | Агрегация по провайдерам и сортировка (done по TPS, затем running/waiting/error) |
| `settings` | `SavedOptions` |
| `history` | `HistoryRecord`, экспорт JSON и CSV |
| `secrets` | Трейт `SecretStore`, `KeyringStore`, хранилище в памяти для тестов |

### Контракт моста (GUI)

`Backend` (QObject CXX-Qt в `crates/provider-gui/src/bridge.rs`) предоставляет свойства только для чтения — `providers`, `results`, `summary`, `history`, `settings`, `running`, `finished`, счётчики, `elapsedMs`, `statusMessage`, `errorMessage`, `keyringMode`, `dbPath`, `keyLocation` — и invokables: `reload`, `addProvider`, `updateProvider`, `deleteProvider`, `toggleProvider`, `selectAllProviders`, `saveSettings`, `startRun`, `cancelRun`, `refreshHistory`, `deleteHistory`, `exportHistoryJson`, `exportHistoryCsv`, `promoteKeysToKeyring`. Задачи Tokio передают события в поток Qt через `qt_thread.queue(...)`; `RunState::apply` отбрасывает события отменённых поколений.

Подробнее — [`docs/DESIGN.md`](docs/DESIGN.md) и [`docs/specs/`](docs/specs/).

### Поток данных

```mermaid
flowchart LR
    UI["GUI (QML) / TUI (ratatui)"] -->|RunOptions + выбранные провайдеры| RS["provider-core::run::RunState"]
    RS -->|GET /models| API["OpenAI-совместимый API"]
    RS -->|POST /chat/completions stream| API
    API -->|SSE-чанки, usage, ошибки| RS
    RS -->|ApiEvent: ModelsLoaded, ModelStarted, ModelChunk, ModelFinished| UI
    UI -->|запись истории| H["EncryptedDb ~/.providertui/providertui.db"]
    UI -->|провайдеры, настройки| S["EncryptedDb ~/.providertui/providertui.db"]
```

## Безопасность

- API-ключи маскируются в интерфейсе и не вшиваются в бинарник.
- Из сообщений об ошибках сервера вырезаются API-ключ и значения после `Authorization:` / `Bearer `.
- Все провайдеры, API-ключи, настройки и история хранятся в одном файле базы, зашифрованном XChaCha20-Poly1305. Мастер-ключ хранится в системном хранилище ОС (сервис `provider-tui`, аккаунт `db-key`), когда оно доступно. Если хранилище недоступно, ключ сохраняется в `~/.providertui/db.key` — в «Настройках» это режим «Файл ключа»; файл не защищён ОС и защищает только скопированный файл базы. Кнопка «Перенести ключ в хранилище ОС» переносит ключ в хранилище ОС и удаляет `db.key`.
- В файле базы нет открытых API-ключей и промптов.
- Файлы экспорта истории (JSON/CSV) — явно выбранные пользователем файлы; в них только параметры запуска и результаты, без API-ключей.
- В Unix каталог базы создаётся с правами `0700`, файлы — с правами `0600`.

## Лицензия

[MIT](LICENSE)

## Благодарности

- [Qt](https://www.qt.io/) и [CXX-Qt](https://github.com/KDAB/cxx-qt) — стек GUI.
- [ratatui](https://ratatui.rs/) и [crossterm](https://github.com/crossterm-rs/crossterm) — терминальный интерфейс.
- Иконки интерфейса — [Lucide](https://lucide.dev/) (ISC); иконки брендов — [Simple Icons](https://simpleicons.org/) (CC0) и LobeHub icons (MIT).
