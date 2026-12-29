#![cfg_attr(windows, windows_subsystem = "windows")]

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString, QUrl};
use std::io::Write as _;
use std::path::PathBuf;

pub mod bridge;
pub mod convert;

unsafe extern "C" {
    fn provider_tui_set_window_icon();
    fn provider_tui_enable_native_frame();
    fn provider_tui_install_message_handler();
}

fn app_log_path() -> Option<PathBuf> {
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"))?;
    Some(PathBuf::from(home).join(".providertui").join("logs").join("app.log"))
}

/// Best-effort crash log for release builds where stderr is not visible.
fn install_panic_logger() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        default_hook(info);
        let Some(path) = app_log_path() else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if std::fs::metadata(&path).is_ok_and(|meta| meta.len() > 1024 * 1024) {
            let rotated = path.with_extension("log.1");
            let _ = std::fs::remove_file(&rotated);
            let _ = std::fs::rename(&path, &rotated);
        }
        let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        else {
            return;
        };
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|message| (*message).to_owned())
            .or_else(|| payload.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "non-string panic payload".to_owned());
        let location = info
            .location()
            .map_or_else(|| "unknown location".to_owned(), ToString::to_string);
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let _ = writeln!(file, "{timestamp} [panic] {location}: {message}");
    }));
}

fn main() {
    install_panic_logger();
    QQuickStyle::set_style(&QString::from("Basic"));

    let runtime = tokio::runtime::Runtime::new().expect("не удалось создать среду выполнения Tokio");
    let _ = bridge::RUNTIME_HANDLE.set(runtime.handle().clone());

    let mut app = QGuiApplication::new();
    // Must run after QGuiApplication exists and before the first window is created.
    unsafe { provider_tui_install_message_handler() };
    unsafe { provider_tui_set_window_icon() };
    unsafe { provider_tui_enable_native_frame() };

    let mut engine = QQmlApplicationEngine::new();

    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from(
            "qrc:/qt/qml/ProviderTui/qml/main.qml",
        ));
    }

    if let Some(app) = app.as_mut() {
        app.exec();
    }

    drop(runtime);
}
