use cxx_qt_build::{CxxQtBuilder, QmlModule, QResource, QResources};
use qt_build_utils::QResourceFile;
use std::{
    fs,
    path::{Path, PathBuf},
};

fn collect_qml(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_qml(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "qml") {
            out.push(path);
        }
    }
}

/// `assets/icons/*.svg` (alias `icons/<name>.svg`), plus `assets/icon.svg` and `assets/icon.ico`,
/// mounted at `qrc:/qt/qml/ProviderTui/assets/...`.
fn icon_resources() -> QResources {
    let mut icons: Vec<PathBuf> = fs::read_dir("assets/icons")
        .expect("assets/icons missing")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "svg"))
        .collect();
    icons.sort();

    let mut resource = QResource::new().prefix("/qt/qml/ProviderTui/assets");
    for path in icons {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .expect("icon file name");
        resource = resource.file(QResourceFile::new(&path).alias(format!("icons/{name}")));
    }
    for name in ["icon.svg", "icon.ico"] {
        let path = format!("assets/{name}");
        resource = resource.file(QResourceFile::new(&path).alias(name));
    }

    QResources::new().resource(resource)
}

fn main() {
    println!("cargo::rerun-if-changed=qml");
    println!("cargo::rerun-if-changed=assets/icons");
    println!("cargo::rerun-if-changed=assets/icon.svg");
    println!("cargo::rerun-if-changed=assets/icon.ico");
    println!("cargo::rerun-if-changed=src/window_icon.cpp");

    let mut qml_files = Vec::new();
    collect_qml(Path::new("qml"), &mut qml_files);
    qml_files.sort();

    CxxQtBuilder::new_qml_module(
        QmlModule::new("ProviderTui")
            .version(1, 0)
            .qml_files(qml_files),
    )
    .qt_module("Quick")
    .qt_module("Svg")
    .qrc_resources(icon_resources())
    .files(["src/bridge.rs"])
    .cpp_file("src/window_icon.cpp")
    .build();
}
