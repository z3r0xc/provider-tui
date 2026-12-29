# Encrypted storage DB — спецификация

Статус: принято (2026-12-29). Заменяет три JSON/JSONL-файла одним зашифрованным SQLite-файлом.

## Требование пользователя

Ключи и данные (провайдеры с API-ключами, настройки, история) хранятся не в открытых JSON-файлах и не в temp, а в одном **зашифрованном файле-БД** в каталоге `~/.providertui/`.

## Путь и формат

- Каталог: `~/.providertui/` (`expand_home("~/.providertui")`), `create_dir_all` при первом обращении.
- Файл БД: `~/.providertui/providertui.db` (env `PROVIDER_TUI_DB` переопределяет путь к БД целиком — для тестов/QA/TUI `--config PATH`).
- Контейнер: `MAGIC(b"PTUIDB01", 8 байт) || NONCE(24) || XChaCha20-Poly1305 ciphertext(SQLite database image)`; ключ 32 байта; AAD = `b"PTUIDB01"`.
- Запись атомарная: `providertui.db.tmp` рядом с БД в `~/.providertui/` (уже зашифрованные байты, не системный temp) → `fs::rename`; на Unix права `0600` на файл и `0700` на каталог (до rename), temp удаляется при ошибке. Ошибка/отсутствие ключа → нет частичной записи.
- **Конкурентность**: каждая операция — read-modify-write (decrypt → `:memory:` SQLite → mutate → serialize → encrypt → atomic write). Вся транзакция «чтение→запись» выполняется под **одним мьютексом на процесс** (статический `Mutex`/реестр по ключу пути; для ещё не существующего файла нормализовать `parent canonicalize + file_name`, а не `canonicalize` самого файла), иначе параллельные вызовы из tokio-задач GUI (`append_history`, `save_settings`, `save_providers`) затирают друг друга и дублируют `seq`. Держать `Connection` в QML-объекте не нужно. Ограничение: мьютекс внутрипроцессный; при одновременной записи из GUI и TUI возможна потеря последнего изменения (last-writer-wins) — допустимо, описать в README; файл не повреждается благодаря atomic rename.
- Внутри — обычная SQLite-база (rusqlite, фича `bundled` + `serialize`): открываем `:memory:`, `deserialize` расшифрованного образа, операции, `serialize` обратно, шифруем, пишем.

## Ключ шифрования (master key)

- 32 случайных байта (`rand`/`getrandom`), base64 в:
  1. **OS keyring** (существующий `keyring` crate, service `provider-tui`, account `db-key`) — режим `keyring` (приоритет);
  2. fallback: файл `~/.providertui/db.key` (base64, `0600` на Unix) — режим `keyfile`, если keyring недоступен.
- Первый запуск (файла БД ещё НЕТ): ключ генерируется и сохраняется (keyring → fallback keyfile).
- **Если файл БД уже существует, новый ключ НЕ генерируется**: ищем существующий в keyring, затем в `db.key`; если ни там, ни там ключа нет — `ConfigError::Invalid("ключ шифрования базы данных не найден…")`, файл БД не трогаем.
- Автоматического переноса ключа в `open` нет: перенос `db.key` → keyring выполняется только явным вызовом `promote_key_to_keyring` (кнопка в Settings). `key_mode()` возвращает режим, зафиксированный при `open`/`promote`.
- `keyringMode`: `"keyring"` | `"keyfile"` | `"unavailable"`. В UI и README режим `keyfile` честно называется «файл ключа» (защита только самого файла БД при копировании), а не «защищено хранилищем ОС».
- Операция «Перенести ключ в хранилище ОС» (бывш. «Перенести ключи в хранилище ОС»): если режим `keyfile` — записать тот же master key в keyring, удалить `db.key`, переключить режим на `keyring` (БД пере-шифровать не нужно, ключ тот же). Идемпотентно.
- Старый per-provider keyring (`account = имя провайдера`) больше не используется для новых записей.

## Схема

```sql
CREATE TABLE IF NOT EXISTS providers (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE,
  base_url TEXT NOT NULL,
  api_key TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS settings (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  data TEXT NOT NULL  -- JSON SavedOptions
);
CREATE TABLE IF NOT EXISTS history (
  id TEXT PRIMARY KEY,
  started_at_ms INTEGER NOT NULL,
  seq INTEGER NOT NULL,
  data TEXT NOT NULL   -- JSON HistoryRecord
);
```

- Провайдеры: порядок сохраняется (`ORDER BY id`); `save` заменяет весь список (как сейчас), `id` переназначается 1..N.
- `settings`: одна строка `id=1`.
- `history`: `seq = max(seq)+1` при вставке; `load_history` — `ORDER BY seq`; `remove_record` удаляет по `id`.

## Публичный API (`provider-core::storage`)

```rust
pub const DB_FILE_NAME: &str = "providertui.db";
pub fn default_db_path() -> PathBuf;      // PROVIDER_TUI_DB | ~/.providertui/providertui.db
pub fn db_dir(path: &Path) -> PathBuf;    // parent
pub struct EncryptedDb { path: PathBuf, key: [u8; 32], key_mode: KeyMode }
pub enum KeyMode { Keyring, Keyfile, Unavailable }
impl EncryptedDb {
  pub fn open(path: &Path) -> Result<Self, ConfigError>;         // ключ: keyring -> keyfile; новый ключ только если файла БД нет; миграция legacy при создании новой БД
  pub fn with_key(path: &Path, key: [u8; 32], mode: KeyMode) -> Self; // тесты (реальный keyring не трогаем)
  pub fn key_mode(&self) -> KeyMode;
  pub fn load_providers(&self) -> Result<Vec<Provider>, ConfigError>;
  pub fn save_providers(&self, providers: &[Provider]) -> Result<(), ConfigError>; // validate перед записью
  pub fn load_settings(&self) -> Result<Option<SavedOptions>, ConfigError>;
  pub fn save_settings(&self, options: &SavedOptions) -> Result<(), ConfigError>;
  pub fn load_history(&self) -> Result<Vec<HistoryRecord>, ConfigError>;
  pub fn append_history(&self, record: &HistoryRecord) -> Result<(), ConfigError>;
  pub fn remove_history(&self, id: &str) -> Result<bool, ConfigError>;
  pub fn promote_key_to_keyring(&self) -> Result<bool, ConfigError>; // true если переключились
}
```

Старые функции-обёртки `settings::*`, `history::*`, `secrets::ProviderStore`, `config::load_store/save_store/write_providers/read_providers` либо заменяются вызовами `EncryptedDb` в потребителях, либо (если нужны для legacy-импорта/экспорта) остаются как `legacy`-хелперы. Экспорт истории `export_json/export_csv` не меняется (явно выбранный пользователем файл).

## Legacy-миграция

При `EncryptedDb::open`: legacy-импорт выполняется **только** когда `path` — дефолтный путь (`default_db_path()` без `PROVIDER_TUI_DB`-override и не переданный явно тестовый путь) и файла БД ещё не существует; для тестов/QA — отдельная функция `import_legacy_into(db, sources: &LegacySources)` с явными путями (или `with_key` + ручной импорт), чтобы тесты с временной БД НИКОГДА не читали и не удаляли реальные `~/.provider_tui*` файлы и keyring-записи. Источники: `~/.provider_tui.json` / `~/.provider_tui_settings.json` / `~/.provider_tui_history.jsonl`:
1. импортировать провайдеров (пустой `api_key` в JSON → попытаться взять из keyring `provider-tui/<name>`, ошибки keyring игнорировать), настройки, историю;
2. записать БД (атомарно);
3. после успешной записи удалить legacy-файлы и per-provider keyring-записи (best-effort, ошибки не валить).
Если файл БД уже есть — legacy-файлы не трогаются.

## Потребители

- `provider-tui` (cli.rs/app.rs): `--config PATH` = путь к БД (help обновить), загрузка/сохранение провайдеров через `EncryptedDb`.
- `provider-gui` (bridge.rs): один `db_path: PathBuf`; свойства QML: вместо `configPath/settingsPath/historyPath` — `dbPath`, `keyLocation` (путь `db.key` или пусто), `keyringMode`; `promoteKeysToKeyring` → `promote_key_to_keyring`; все save/load — через `EncryptedDb`. Существующие QML-свойства, если проще, оставить алиасами, но SettingsPage показывает одну строку «База данных» и блок ключа. После перехода на БД переснять скриншот Settings (и обновить README/README.ru).
- QML SettingsPage: секция «Пути к файлам» → «Хранилище»: путь к БД (моно), статус ключа (OS keyring / файл ключа) и кнопка переноса; убрать 3 пути.
- README/README.ru/CHANGELOG: обновить пути/описание хранилища; env `PROVIDER_TUI_DB`; legacy env только для импорта.

## Криптография и безопасность

- AEAD: XChaCha20-Poly1305 (`chacha20poly1305` crate), случайный 24-байтный nonce на каждую запись.
- AAD: `b"PTUIDB01"`.
- Неверный ключ / повреждённый файл / неверный magic → `ConfigError::Invalid("не удалось расшифровать базу данных: …")`, исходный файл не перезаписывается.
- Ключ не логируется; в ошибках не выводить ключ/пароли.
- Формат файла: `PTUIDB01` (8 байт) + nonce 24 байта + ciphertext; nonce случайный на каждую запись, AAD `b"PTUIDB01"`.
- API `rusqlite` (`serialize`/`deserialize`) сверять с исходниками скачанного крейта в cargo registry до кода (флаги `SQLITE_DESERIALIZE_FREEONCLOSE`, время жизни буфера).
- Тесты: round-trip провайдеров/настроек/истории; файл на диске не содержит открытых `sk-...`/prompt-текста; неверный ключ → ошибка; две записи дают разные nonce; миграция legacy-файлов удаляет их после импорта; promote key → keyfile удалён, режим keyring; существующая БД без доступного ключа → ошибка без создания нового ключа; параллельные `append_history` из нескольких потоков не теряют записи и не дублируют seq; `0600` на Unix (cfg(unix)). Все тесты — только `with_key`/`MemorySecrets` (реальный Credential Manager не дёргать; `EncryptedDb::open` в тестах — только с временным `PROVIDER_TUI_DB`-путём и отсутствующим keyring-ключом).

## Логи (production)

- В `main.rs` установить Qt message handler (C++ хелпер в `window_icon.cpp` или новый `src/logging.cpp`) и panic hook: писать в `~/.providertui/logs/app.log` (создавать каталог, ротация по размеру ~1 МБ → `app.log.1`), а не в `~/.provider_tui_crash.log`. Debug-сборка тоже GUI-подсистема, поэтому единственный источник диагностики — этот лог.

## Приёмка

- `cargo test -p provider-core -p provider-tui` (старые тесты обновлены под новый API) и GUI-тесты зелёные; clippy без новых предупреждений.
- OPT-тесты миграции keyring с `MemorySecrets` (без обращения к реальному keyring в тестах).
- Живой запуск GUI с временным `PROVIDER_TUI_DB` — провайдеры сохраняются, прогон+история+экспорт работают; файл БД создаётся в указанном каталоге, а не в temp/JSON.
