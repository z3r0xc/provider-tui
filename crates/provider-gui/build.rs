use cxx_qt_build::{CxxQtBuilder, QmlModule};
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

fn main() {
    println!("cargo::rerun-if-changed=qml");

    let mut qml_files = Vec::new();
    collect_qml(Path::new("qml"), &mut qml_files);
    qml_files.sort();

    CxxQtBuilder::new_qml_module(
        QmlModule::new("ProviderTui")
            .version(1, 0)
            .qml_files(qml_files),
    )
    .qt_module("Quick")
    .files(["src/bridge.rs"])
    .build();
}
