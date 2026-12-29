use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QQuickStyle, QString, QUrl};

pub mod bridge;
pub mod convert;

fn main() {
    QQuickStyle::set_style(&QString::from("Basic"));

    let runtime = tokio::runtime::Runtime::new().expect("не удалось создать среду выполнения Tokio");
    let _ = bridge::RUNTIME_HANDLE.set(runtime.handle().clone());

    let mut app = QGuiApplication::new();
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
