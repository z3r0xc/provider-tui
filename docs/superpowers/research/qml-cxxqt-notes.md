# QML + CXX-Qt 0.10 notes (provider-gui)
Reference for `crates/provider-gui`: Qt 6.10, CXX-Qt 0.10, Basic dark style, Windows/MSVC.
## 1. CXX-Qt 0.10
**1.1 Deps + build.rs** — deps: `cxx = "1.0"`, `cxx-qt = "0.10"`, `cxx-qt-lib = { version = "0.10", features = ["qt_full"] }`; build-dep `cxx-qt-build = "0.10"`. `CxxQtBuilder` needs `qmake` in `PATH` or `QMAKE=.../qmake.exe`. QML imports (`QtQuick.Dialogs`, `QtQuick.Effects`) need no `.qt_module(...)` in dynamic Qt builds.
```rust
// crates/provider-gui/build.rs
use cxx_qt_build::{CxxQtBuilder, QmlModule};
fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("ProviderTui").version(1, 0).qml_file("qml/main.qml"))
        .files(["src/bridge.rs"]) // every file with #[cxx_qt::bridge]
        .build();
}
```
### 1.2 Bridge: properties, invokables, signals
```rust
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");  type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qurl.h");     type QUrl = cxx_qt_lib::QUrl;
        include!("cxx-qt-lib/qvariant.h"); type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qlist.h");    type QList_QVariant = cxx_qt_lib::QList<QVariant>; // == QVariantList
        include!("cxx-qt-lib/qmap.h");
        type QMap_QString_QVariant = cxx_qt_lib::QMap<cxx_qt_lib::QMapPair_QString_QVariant>;
    }
    extern "RustQt" {
        #[qobject] #[qml_element] // QML type "Backend"; rename: #[qml_element = "AppBackend"]
        #[qproperty(QList_QVariant, results, cxx_name = "results")]
        #[qproperty(QString, status, cxx_name = "status")] #[qproperty(bool, running, cxx_name = "running")]
        type Backend = super::BackendRust;

        #[qinvokable] #[cxx_name = "saveProvider"] // no implicit case conversion since 0.7
        fn save_provider(&self, name: &QString, base_url: &QString, api_key: &QString) -> bool;
        #[qinvokable] #[cxx_name = "formatError"] fn format_error(&self, msg: &QString) -> QString;
        #[qinvokable] #[cxx_name = "runCheck"] fn run_check(self: Pin<&mut Self>, prompt: &QString, max_tokens: i32);
        #[qsignal] #[cxx_name = "runFinished"] fn run_finished(self: Pin<&mut Self>, ok: bool);
    }
    impl cxx_qt::Threading for Backend {} // gives .qt_thread()
}
#[derive(Default)]
pub struct BackendRust { results: cxx_qt_lib::QList<cxx_qt_lib::QVariant>, status: cxx_qt_lib::QString, running: bool }
impl qobject::Backend {
    pub fn save_provider(&self, name: &cxx_qt_lib::QString, _: &cxx_qt_lib::QString, _: &cxx_qt_lib::QString) -> bool { !name.to_string().is_empty() } // QString: Display
    pub fn format_error(&self, m: &cxx_qt_lib::QString) -> cxx_qt_lib::QString { cxx_qt_lib::QString::from(format!("Ошибка: {m}")) }
    pub fn run_check(mut self: core::pin::Pin<&mut Self>, _: &cxx_qt_lib::QString, _: i32) {
        self.as_mut().set_running(true); // emits runningChanged
        self.as_mut().set_status(cxx_qt_lib::QString::from("Выполнение..."));
        self.as_mut().run_finished(true); // emit signal
    }
}
```
* `#[qproperty(TYPE, field)]` needs a matching struct field; generates Rust `field()`/`set_field()` and NOTIFY `field_changed` (C++ `fieldChanged`). Computed/read-only: `#[qproperty(T, name, READ, NOTIFY = custom_signal)]` (`CONSTANT` forbids WRITE/NOTIFY).
* Invokables: `&self` read-only, `Pin<&mut Self>` mutating; `QString` is opaque -> `&QString` in, `QString` out; `bool`/ints/floats map directly. `QString::from("...")`/`from(String)`, `qstr.to_string()`. `QVariant::from(&T)` for `T: QVariantValue` (bool, ints, floats, QString, QUrl, `QList<QVariant>`, `QMap<QMapPair_QString_QVariant>`, ...); `variant.value::<T>() -> Option<T>`. Multi-word names: `#[cxx_name = "..."]` or `#[auto_cxx_name]` on the `extern "RustQt"` block.
* Signals: `#[qsignal]`, emit `self.run_finished(ok)`; QML `Connections { target: backend; function onRunFinished(ok) { ... } }`.
* `#[qml_singleton]` (+ `#[qml_element]`) = lazy singleton, use `Backend.results` (no `id`); plain `#[qml_element]` = `Backend { id: backend }` in QML; `#[qml_uncreatable]` = returned from Rust only.
**1.3 Background thread / tokio -> QObject (CxxQtThread)** — QObjects are `!Send + !Sync`; never touch them off the Qt thread. `CxxQtThread` is `Send + Sync + Clone`; `queue(FnOnce(Pin<&mut T>) + Send + 'static)` runs on the QObject's thread (docs.rs `Threading`). Replace `run_check` above:
```rust
use cxx_qt::{CxxQtType, Threading}; // CxxQtType for .rust()/.rust_mut()
impl qobject::Backend {
    pub fn run_check(self: core::pin::Pin<&mut Self>, _: &cxx_qt_lib::QString, _: i32) {
        let qt_thread = self.qt_thread();               // Send + Sync + Clone
        let handle = tokio::runtime::Handle::current(); // or a Handle stored in main/static
        handle.spawn(async move {
            let rows = vec![("p1".to_owned(), 12u64)]; // network/parse work off Qt thread
            let _ = qt_thread.queue(move |mut backend| { // runs on the Qt thread
                let mut list = cxx_qt_lib::QList::<cxx_qt_lib::QVariant>::default();
                for (provider, tokens) in rows {
                    let mut m = cxx_qt_lib::QMap::<cxx_qt_lib::QMapPair_QString_QVariant>::default();
                    m.insert_clone(&cxx_qt_lib::QString::from("provider"), &cxx_qt_lib::QVariant::from(&cxx_qt_lib::QString::from(provider)));
                    m.insert_clone(&cxx_qt_lib::QString::from("tokens"), &cxx_qt_lib::QVariant::from(&tokens));
                    list.append(cxx_qt_lib::QVariant::from(&m));
                }
                backend.as_mut().set_results(list);
                backend.as_mut().set_running(false); backend.as_mut().run_finished(true);
            }); // .ok(), not .unwrap(): QObject may be destroyed before queue() runs.
        });
    }
}
```
Book `Threading` snippet: `let qt_thread = self.qt_thread(); std::thread::spawn(move || { qt_thread.queue(|mut qobject| { qobject.as_mut().set_title(QString::from(&title)); }).unwrap(); });`
Never `if !is_destroyed() { queue().unwrap() }` (race) — use `queue(...).ok()`. Tokio tasks need a runtime context: store `tokio::runtime::Handle` on the object/static, or build a `Runtime` in `main`. Cancel via abort handles or `AtomicU64` generation in Rust fields and drop stale events in the queued closure. Rust-only fields: `as_ref().rust()` / `as_mut().rust_mut()`.
**1.4 QVariantList property / QML arrays of objects** — `QList<QVariant>` (`QList_QVariant` == `QVariantList`) of `QVariantMap` (`QMap_QString_QVariant` == `QMap<QString,QVariant>` == `QVariantMap`); cxx-qt-lib registers both metatypes, so QML reads a JS array of objects:
```qml
ListView {
    model: backend.results
    delegate: ItemDelegate { required property var modelData; text: modelData.provider + " — " + modelData.tokens }
}
```
`QVariantList` is flat with no per-row change notifications: `set_results` emits `resultsChanged` and resets the view. While streaming, update scalar properties (`running`, `done`, `total`, `elapsedMs`) and rebuild the list only as rows finish (or throttle).
### 1.5 main.rs
```rust
pub mod bridge; // contains #[cxx_qt::bridge] mod qobject
use cxx_qt_lib::{QGuiApplication, QQuickStyle, QQmlApplicationEngine, QString, QUrl};
fn main() {
    QQuickStyle::set_style(&QString::from("Basic")); // before QML imports Controls
    let mut app = QGuiApplication::new(); let mut engine = QQmlApplicationEngine::new();
    if let Some(engine) = engine.as_mut() { engine.load(&QUrl::from("qrc:/qt/qml/ProviderTui/qml/main.qml")); }
    if let Some(app) = app.as_mut() { app.exec(); }
}
```
**1.6 FileDialog / export**
```qml
import QtQuick.Dialogs
FileDialog {
    title: qsTr("Экспорт истории"); fileMode: FileDialog.SaveFile; defaultSuffix: "csv"
    // options: FileDialog.DontUseNativeDialog // uniform Qt dialog instead of native Windows one
    nameFilters: ["CSV (*.csv)", "JSON (*.json)"]; onAccepted: backend.exportCsv(selectedFile) // url
}
```
Needs `QGuiApplication` and `QtQuick.Dialogs` (`windeployqt --qmldir` copies it). Windows uses the native dialog by default; the fallback Quick dialog is independent of the Basic style. Rust takes `&cxx_qt_lib::QUrl` and calls `url.to_local_file_or_default().to_string()` (forward slashes). `SaveFile` confirms overwrite by default.
## 2. Qt 6.10 QML patterns
**2.1 Controls Basic dark theme** — import `QtQuick.Controls.Basic` (compile-time style selection) — Windows defaults to `Windows` style. Runtime alternative: `QQuickStyle::set_style("Basic")` (highest) > `-style Basic` > `QT_QUICK_CONTROLS_STYLE=Basic` > `qtquickcontrols2.conf`, before Controls QML loads. Don't mix `QtQuick.Controls` and `QtQuick.Controls.Basic`.
```qml
import QtQuick
import QtQuick.Controls.Basic
import QtQuick.Layouts
ApplicationWindow {
    id: win
    width: 1180; height: 760; visible: true; title: qsTr("Проверка провайдеров"); color: "#10131a"
    palette.window: "#10131a"; palette.windowText: "#e7eaf0"; palette.text: "#e7eaf0"
    palette.base: "#171b24"; palette.alternateBase: "#1d222d"; palette.mid: "#303849"; palette.placeholderText: "#7c8496"
    palette.button: "#222938"; palette.buttonText: "#e7eaf0"; palette.highlight: "#4c8dff"; palette.highlightedText: "#ffffff"
    Button { text: qsTr("Запуск")
        background: Rectangle { implicitHeight: 36; radius: 8; border.width: 1; border.color: "#3b465c"
            color: parent.down ? "#2d5fc4" : parent.hovered ? "#3f7df0" : palette.button }
        contentItem: Text { text: parent.text; color: palette.buttonText; font.pixelSize: 14 } }
    TextField { placeholderText: qsTr("Фильтр моделей"); color: palette.text
        background: Rectangle { radius: 8; color: palette.base; border.width: 1; border.color: palette.mid } }
    ComboBox { model: ["JSON", "CSV"]
        background: Rectangle { radius: 8; color: palette.button; border.width: 1; border.color: palette.mid }
        contentItem: Text { text: parent.displayText; color: palette.text; leftPadding: 10 }
        delegate: ItemDelegate { required property var modelData; text: modelData } }
}
```
Basic `ScrollBar`: `contentItem: Rectangle { implicitWidth: 6; radius: 3; color: "#4a556b" }`. Avoid ids on `background`/`contentItem` in reusable custom-style files (extra item creation). Native title bar stays light unless frameless or Win32 `DwmSetWindowAttribute(hwnd, 20, 1)`.
### 2.2 MultiEffect (blur / shadow / brightness)
```qml
import QtQuick.Effects
Rectangle { id: card; visible: false; width: 300; height: 80; radius: 12; color: "#1b2230" }
MultiEffect { source: card; anchors.fill: card; shadowEnabled: true; shadowColor: "#000000"
    shadowBlur: 0.6; shadowVerticalOffset: 4; blurEnabled: true; blurMax: 32; blur: 0.2; brightness: 0.1 }
```
Or `layer.enabled: true; layer.effect: MultiEffect { ... }`. Hide the source when using a separate `MultiEffect`. Enable only needed effects; `blurEnabled`/`shadowEnabled`/`maskEnabled`/`blurMax` change the shader — don't animate them (animate `blur`, `brightness`, `saturation`, `colorization`). Full-window blur: `autoPaddingEnabled: false`, `visible: false` when unused.
### 2.3 Animations
```qml
Rectangle {
    Behavior on height  { NumberAnimation { duration: 280; easing.type: Easing.OutCubic } }
    Behavior on color   { ColorAnimation { duration: 180 } }
    Behavior on opacity { NumberAnimation { duration: 150; easing.type: Easing.OutQuad } }
}
Button {
    scale: down ? 0.96 : hovered ? 1.02 : 1.0
    Behavior on scale { NumberAnimation { duration: 120; easing.type: Easing.OutQuad } }
}
ParallelAnimation { // explicit trigger: start()
    NumberAnimation { target: glow; property: "opacity"; from: 0.2; to: 0.9; duration: 700 }; ColorAnimation { target: glow; property: "color"; to: "#ff7a45"; duration: 700 } }
```
`Behavior on` for property changes; `ParallelAnimation`/`SequentialAnimation` for one-shot choreography. A matching state `Transition` overrides a `Behavior`.
### 2.4 StackView transitions
```qml
StackView {
    id: stack; anchors.fill: parent; initialItem: ProvidersPage { backend: backend }
    pushEnter: Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 180 } }
    pushExit:  Transition { NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 180 } }
    popEnter:  Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 180 } }
    popExit:   Transition { NumberAnimation { property: "opacity"; from: 1; to: 0; duration: 180 } }
}
```
`stack.push("HistoryPage.qml")`, `stack.pop()`, back enabled iff `stack.depth > 1`. Root of pushed pages must not use anchors (transitions animate x/y); children may. Customize all four transitions; top-level animations inside a `Transition` run in parallel. Tabs: `Loader`/`StackLayout` or `stack.replace(null, component)`.
### 2.5 ListView / TableView
```qml
ListView {
    id: list
    anchors.fill: parent; clip: true; spacing: 6; model: backend.results
    ScrollBar.vertical: ScrollBar { policy: ScrollBar.AsNeeded }
    delegate: Rectangle {
        required property var modelData; width: list.width; height: 40; radius: 6
        color: ListView.isCurrentItem ? "#25324a" : "#171b24"
        RowLayout {
            anchors.fill: parent; anchors.leftMargin: 12; spacing: 12
            Label { text: modelData.provider; Layout.fillWidth: true; color: "#e7eaf0" }
            Label { text: modelData.status; color: modelData.status === "Ошибка" ? "#ff6b6b" : "#9aa4b8" }
        }
    }
    add: Transition { NumberAnimation { property: "opacity"; from: 0; to: 1; duration: 200 } }
    displaced: Transition { NumberAnimation { properties: "y"; duration: 200; easing.type: Easing.OutCubic } }
}
```
Delegates are recycled: no state inside, use `required property`, read width via `list.width`. A `QVariantList` is single-column; `TableView` needs `QAbstractTableModel` or `Qt.labs.qmlmodels` `TableModel` (no headers by default, use `HorizontalHeaderView`). A `ListView` with `RowLayout` cells is simpler for results and supports add/remove transitions.
**2.6 Charts without QtCharts** — Qt Charts is deprecated since Qt 6.10 and GPLv3/commercial only; use item bars, `Shape`/`ShapePath` (`PathMove`, `PathLine`), or `Canvas` (avoid frequent repaints — texture upload per update):
```qml
import QtQuick
Item {
    id: chart; width: 360; height: 160
    property var values: [12, 30, 22, 48, 36] // e.g. TPS
    property real maxValue: chart.values.reduce(function(a, b) { return Math.max(a, b) }, 1)
    Repeater {
        model: chart.values
        Rectangle {
            required property real modelData; required property int index
            x: 10 + index * (chart.width - 20) / chart.values.length
            width: (chart.width - 20) / chart.values.length - 8
            anchors.bottom: parent.bottom; radius: 4; color: "#4c8dff"
            height: Math.max(2, (modelData / chart.maxValue) * (chart.height - 24))
            Behavior on height { NumberAnimation { duration: 300; easing.type: Easing.OutCubic } }
        }
    }
}
```
## 3. Windows specifics
**3.1 Frameless window + custom title bar** — Qt 6.10 has `Window.startSystemMove()` / `startSystemResize(edges)` (since 6.8):
```qml
ApplicationWindow {
    id: win
    flags: Qt.FramelessWindowHint; color: "transparent"
    header: Rectangle {
        height: 40; color: "#121722"; radius: 10
        MouseArea { anchors.fill: parent; onPressed: win.startSystemMove() }
        Row { anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter
            Button { text: "—"; onClicked: win.showMinimized() }
            Button { text: win.visibility === Window.Maximized ? "❐" : "□"; onClicked: win.visibility === Window.Maximized ? win.showNormal() : win.showMaximized() }
            Button { text: "✕"; onClicked: win.close() } }
    }
    // Resize: 6px MouseAreas on edges -> win.startSystemResize(Qt.LeftEdge / Qt.TopEdge / ...)
}
```
Frameless loses native DWM shadow, Snap Layouts and edge maximization on Windows — add edge resize handles and test min/max/restore. With native frame, title bar dark needs Win32 `DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE=20, 1)`.
**3.2 Style: env vs C++** — priority: `QQuickStyle::setStyle("Basic")` > `-style Basic` > `QT_QUICK_CONTROLS_STYLE=Basic` > `qtquickcontrols2.conf`; configure before QML loads. `import QtQuick.Controls.Basic` makes selection compile-time and ignores runtime style. Use `set_style` in `main.rs` as fallback.
**3.3 DPI** — Qt 6 scales automatically; Windows is Per-Monitor DPI Aware V2 (no `AA_EnableHighDpiScaling`, removed in Qt 6). QML units are device-independent pixels; rounding policy defaults to `PassThrough` (175% -> 1.75). `QT_SCALE_FACTOR=2` / `QT_SCALE_FACTOR_ROUNDING_POLICY=Round` are testing aids.
### 3.4 Deployment (windeployqt)
```bat
C:\Qt\6.10.3\msvc2022_64\bin\qtenv2.bat
set QMAKE=C:/Qt/6.10.3/msvc2022_64/bin/qmake.exe
cargo build --release -p provider-gui
C:\Qt\6.10.3\msvc2022_64\bin\windeployqt.exe --release --qmldir crates\provider-gui\qml target\release\provider-gui.exe
```
`--qmldir` runs `qmlimportscanner` and copies Qt DLLs, `platforms\qwindows.dll` and QML modules (QtQuick, Controls/Basic, Effects, Dialogs). Re-run after adding QML imports. MSVC runtime copied unless `--no-compiler-runtime`; ship the official VC++ Redistributable instead.
## Sources
- CXX-Qt book: https://kdab.github.io/cxx-qt/book/ ; threading: https://github.com/KDAB/cxx-qt/blob/main/examples/qml_features/rust/src/threading.rs ; CxxQtThread/Threading: https://docs.rs/cxx-qt/0.10.0/cxx_qt/struct.CxxQtThread.html , https://docs.rs/cxx-qt/0.10.0/cxx_qt/trait.Threading.html
- Bridge: https://kdab.github.io/cxx-qt/book/bridge/extern_rustqt.html , https://kdab.github.io/cxx-qt/book/concepts/types.html ; build: https://docs.rs/cxx-qt-build/0.10.0/cxx_qt_build/struct.QmlModule.html , https://docs.rs/cxx-qt-build/0.10.0/cxx_qt_build/struct.CxxQtBuilder.html ; cxx-qt-lib: https://docs.rs/cxx-qt-lib/0.10.0/cxx_qt_lib/
- Controls: https://doc.qt.io/qt-6/qtquickcontrols-styles.html , https://doc.qt.io/qt-6/qtquickcontrols-customize.html , https://doc.qt.io/qt-6/qtquickcontrols-basic.html ; MultiEffect: https://doc.qt.io/qt-6/qml-qtquick-effects-multieffect.html ; Behavior: https://doc.qt.io/qt-6/qml-qtquick-behavior.html
- StackView: https://doc.qt.io/qt-6/qml-qtquick-controls-stackview.html ; ListView: https://doc.qt.io/qt-6/qml-qtquick-listview.html ; TableView: https://doc.qt.io/qt-6/qml-qtquick-tableview.html ; Shapes: https://doc.qt.io/qt-6/qtquick-shapes-qmlmodule.html , https://doc.qt.io/qt-6/qml-qtquick-shapes-shape.html
- Canvas: https://doc.qt.io/qt-6/qml-qtquick-canvas.html ; Charts deprecation: https://doc.qt.io/qt-6/qtcharts-overview.html ; FileDialog: https://doc.qt.io/qt-6/qml-qtquick-dialogs-filedialog.html ; Window: https://doc.qt.io/qt-6.10/qml-qtquick-window.html
- DPI: https://doc.qt.io/qt-6/highdpi.html ; Deploy: https://doc.qt.io/qt-6/windows-deployment.html ; QVariantList/Map in QML: https://doc.qt.io/qt-6/qtqml-cppintegration-data.html
