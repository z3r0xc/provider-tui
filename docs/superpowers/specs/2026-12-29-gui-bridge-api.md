# provider-gui: контракт моста Rust ↔ QML

Дата: 2026-12-29
Статус: контракт (CXX-Qt 0.10, Qt 6.10, модуль `ProviderTui` 1.0)

Справочник по CXX-Qt/QML: `docs/superpowers/research/qml-cxxqt-notes.md`.
Общий контекст: `docs/superpowers/specs/2026-12-29-workspace-core-gui.md`.

## Владение файлами

- **GuiBackend**: `crates/provider-gui/Cargo.toml`, `build.rs`, `src/**`.
- **GuiQml**: `crates/provider-gui/qml/**`.

`build.rs` рекурсивно собирает все `qml/**/*.qml` в `QmlModule::new("ProviderTui").version(1, 0)` (через `QmlModule::qml_file` для каждого файла или `qml_directory`, как позволяет API 0.10), плюс `files(["src/bridge.rs"])`. Новые QML-файлы не требуют правок `build.rs`.

## Ресурсы и иконка окна

- `build.rs` кладёт `assets/icons/*.svg` (алиасы `icons/<name>.svg`) и `assets/icon.svg`, `assets/icon.ico` в qrc с префиксом `/qt/qml/ProviderTui/assets`; в QML: `qrc:/qt/qml/ProviderTui/assets/icons/<name>.svg`, `qrc:/qt/qml/ProviderTui/assets/icon.svg`, `qrc:/qt/qml/ProviderTui/assets/icon.ico`. Подключён Qt-модуль `Svg` (загрузка SVG через `Image`).
- Иконка окна/панели задач: `main.rs` после создания `QGuiApplication` вызывает C-функцию `provider_tui_set_window_icon` из `src/window_icon.cpp` (компилируется `CxxQtBuilder::cpp_file`), которая делает `QGuiApplication::setWindowIcon(QIcon(":/qt/qml/ProviderTui/assets/icon.ico"))` — в cxx-qt-lib 0.10 обёртки `QIcon`/`setWindowIcon` нет.

## QML-тип

`Backend { id: backend }` — единственный QObject моста (`#[qobject] #[qml_element]`). Все свойства только читаются из QML (read-only для QML не требуется — QML их не пишет).

## Свойства (qproperty)

| Свойство | Тип QML | Значение |
|---|---|---|
| `providers` | array<object> | `{ name: string, baseUrl: string, maskedKey: string, selected: bool, brand: string }` — `brand` = стем иконки `assets/icons/<brand>.svg` по хосту/порту `baseUrl` (`brand_for_url`): `openai`, `anthropic`, `google`, `googlegemini`, `meta`, `mistralai`, `groq`, `ollama`, `huggingface`, `deepseek`, `xai`, `qwen`, `kimi`, `zhipu`, `openrouter`, иначе `server` |
| `results` | array<object> | плоский список в порядке `provider_core::summary::summarize` (провайдеры по алфавиту, модели внутри: Done по убыванию TPS → Running → Waiting → Error). Поля: `provider`, `model`, `status` (`"waiting"|"running"|"done"|"error"`), `statusText` (рус.), `ttftMs`, `generationMs`, `totalMs` (f64, `-1` если нет), `tokens`, `reasoning`, `promptTokens`, `chunks` (i32), `stream` (bool), `tps` (f64, `-1` если нет), `error` (string, `""` если нет), `active` (bool) |
| `summary` | array<object> | `{ name, total, done, errors, avgTps (-1), bestModel (""), bestTps (-1) }` |
| `history` | array<object> | новые сверху (по `startedAtMs` desc): `{ id, startedAtMs (double), durationMs, options: { filters: [string], prompt, maxTokens, concurrency, timeoutSecs }, results: [объекты как в results, с statusText] }` |
| `settings` | object | `{ filters: [string], prompt: string, maxTokens: int, concurrency: int, timeoutSecs: double }` |
| `running` | bool | идёт прогон |
| `finished` | bool | последний прогон завершён |
| `totalCount`, `doneCount`, `errorCount`, `pendingCount` | int | счётчики текущего/последнего прогона |
| `elapsedMs` | double | мс с начала прогона (0 если не идёт) |
| `statusMessage` | string | короткое сообщение (успех/операция), напр. «Ключи перенесены в хранилище ОС: N» |
| `errorMessage` | string | последняя ошибка операции (валидация формы, ошибка сохранения/экспорта); пустая строка если нет |
| `keyringMode` | bool | true если провайдеры сохраняются через keyring (`ProviderStore::keyring`) |
| `configPath` | string | путь к JSON провайдеров |
| `settingsPath` | string | путь к JSON настроек |
| `historyPath` | string | путь к JSONL истории |

Примечание: для QVariantList используем `cxx_qt_lib::QList<cxx_qt_lib::QVariant>` + `QMap<cxx_qt_lib::QMapPair_QString_QVariant>` (см. notes §1.4).

## Инвокаблы (camelCase через `#[cxx_name]`)

Все возвращают `bool` = успех (если не указано иное). При ошибке выставляют `errorMessage` (рус.) и возвращают `false`.

- `reload()` — загружает провайдеров через `ProviderStore::keyring(config_path)` + `ProviderStore::load`, настройки через `load_settings(default_settings_path())` (нет файла → `SavedOptions::default()`), историю через `load_history(default_history_path())`, обновляет `settings` и все свойства. Вызывается из `Component.onCompleted`.
- `addProvider(name, baseUrl, apiKey)` — `Provider::validate`; дубликат имени → ошибка; сохраняет через `store.save`.
- `updateProvider(index, name, baseUrl, apiKey)` — пустой `apiKey` означает «оставить прежний ключ».
- `deleteProvider(index)` — удаляет провайдера, сохраняет (устаревшие секреты удаляет `ProviderStore::save`).
- `toggleProvider(index, selected: bool)` и `selectAllProviders(selected: bool)` — только меняют флаг `selected` в состоянии (не сохраняют в JSON) и переэмитят `providers`.
- `saveSettings(filters: QString /* через запятую или перевод строки */, prompt: QString, maxTokens: i32, concurrency: i32, timeoutSecs: f64)` — парсит фильтры (trim, отбросить пустые), валидирует через `to_options`, сохраняет `SavedOptions` через `save_settings`; обновляет `settings`.
- `startRun()` — проверяет: не `running`, есть хотя бы один выбранный провайдер, настройки валидны (`SavedOptions::to_options`). Создаёт `RunOptions`, запускает `RunState::start(&handle, &selected_providers, options)`; запускает задачу-форвардер событий из `UnboundedReceiver<ApiEvent>` через `qt_thread.queue(...)`, плюс тикер каждые 100 мс для `elapsedMs`/`pendingCount`. Применение событий и обновление `results`/`summary`/счётчиков — только на Qt-потоке. В конце прогона (после `is_finished()`) — собрать `HistoryRecord::from_run(now_ms().to_string(), начато мс, elapsed_ms, &options, &run.results)`, `append_record`, обновить `history`, выставить `running=false`, `finished=true`, `statusMessage` («Проверка завершена: N моделей, ошибок M»).
- `cancelRun()` — `RunState::cancel()`; форвардер завершается сам (канал закрыт); `running=false`, `finished=false`.
- `refreshHistory()` — перечитать `load_history`, отсортировать по `startedAtMs` desc, обновить `history`.
- `deleteHistory(id)` — `remove_record` + обновить `history`.
- `exportHistoryJson(id, fileUrl: QUrl)` и `exportHistoryCsv(id, fileUrl: QUrl)` — найти запись в истории по id, `url.to_local_file_or_default().to_string()` → путь, `export_json`/`export_csv`; на успехе `statusMessage`.
- `migrateKeys() -> i32` (или int) — `ProviderStore::keyring(path).migrate()`, перезагрузить провайдеров; `statusMessage` с числом.

Сигналов сверх автоматических NOTIFY (`<prop>Changed`) не требуется; QML подписывается на свойства.

## Потоки и рантайм

- `main.rs` создаёт один `tokio::runtime::Runtime` и хранит `Handle` (например, в `static OnceLock<Handle>` или в `BackendRust`), рантайм живёт до конца `main`.
- `BackendRust` хранит: `run: RunState`, `providers: Vec<Provider>`, `selected: Vec<bool>`, `store: ProviderStore`, `options: SavedOptions`, `history_records: Vec<HistoryRecord>`, `running: bool`, `history_path`, `config_path`, `settings_path`.
- Задачи tokio не трогают QObject; только `qt_thread.queue(...).ok()`. Отменённые/устаревшие события отбрасываются `RunState::apply` (проверка `generation`).
- При `startRun`: после `RunState::start` spawn-ится форвардер: `while let Some(event) = rx.recv().await { let qt = qt_thread.clone(); let _ = qt.queue(move |mut b| { b.as_mut().apply_run_event(event); }); }` + отдельная задача-тикер `loop { sleep(100ms); queue(update_elapsed) }` с остановкой при `running == false`/закрытом канале (проверять `Arc<AtomicBool>` или `qt_thread.is_destroyed()`).
- `apply_run_event` (не invokable, `impl qobject::Backend`): `self.rust_mut().run.apply(event)`, затем пересобрать `results`/`summary`/счётчики; если `run.is_finished()` — завершить прогон и записать историю.

## Что показывает QML (GuiQml)

- Тёмная тема, шрифт по умолчанию (кириллица ок), `import QtQuick.Controls.Basic`, `import ProviderTui 1.0`.
- Боковое меню/таб-бар: Провайдеры · Проверка · История · Настройки; плавные переходы (StackView/Loader + анимации), анимированный индикатор активного пункта.
- **Провайдеры**: карточки/строки с именем, baseUrl, маской ключа, чекбоксом выбора; добавить/изменить/удалить (диалог с полями Имя, Base URL, API-ключ, ошибка `backend.errorMessage`, подтверждение удаления); анимации появления/исчезновения/наведения.
- **Проверка**: поля настроек (prompt, maxTokens, concurrency, timeoutSecs, фильтры моделей через запятую/перенос), кнопки «Сохранить», «Запустить», «Отменить»; прогресс-бар с анимацией, счётчики done/total/errors/elapsed, карточки сводки по провайдерам (avg TPS, best model), список моделей с анимированными TPS-полосами, статусами (пульсирующий индикатор Running), панель деталей выбранной модели (ошибка/метрики); столбчатая диаграмма TPS и TTFT по моделям (Repeater + анимация высоты).
- **История**: список запусков (дата/время локально из startedAtMs, длительность, число моделей/ошибок), выбор запуска → сводка + таблица результатов + диаграмма, экспорт JSON/CSV через `QtQuick.Dialogs` FileDialog, удаление запуска.
- **Настройки**: те же дефолты запуска + кнопка «Сохранить», статус keyring/пути (`configPath`, `settingsPath`, `historyPath`), кнопка «Перенести ключи в хранилище ОС» (`migrateKeys`), вывод `statusMessage`/`errorMessage`.
- Все пользовательские строки на русском.

## Проверка

- GuiBackend: `export QMAKE=C:/Qt/6.10.3/msvc2022_64/bin/qmake.exe; cargo build -p provider-gui` (и `cargo build --release` по желанию); `cargo clippy -p provider-gui --all-targets`; offscreen smoke: `QT_QPA_PLATFORM=offscreen PATH="$(cygpath -w /c/Qt/6.10.3/msvc2022_64/bin);$(cygpath -w "$PATH")" timeout 5 ./target/debug/provider-gui.exe` — не должно быть QML-ошибок в stderr (exit 124 = окно живо).
- GuiQml: `C:/Qt/6.10.3/msvc2022_64/bin/qmllint.exe -I crates/provider-gui/qml -I C:/Qt/6.10.3/msvc2022_64/qml crates/provider-gui/qml/main.qml crates/provider-gui/qml/**/*.qml` (или все qml-файлы списком) — без syntax error; отчёт с предупреждениями.
