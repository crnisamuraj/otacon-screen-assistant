use cxx_qt_build::{CxxQtBuilder, QmlModule};
fn main() {
    println!("cargo:rerun-if-changed=src/native.h");
    let module = CxxQtBuilder::new_qml_module(QmlModule::new("Otacon").qml_file("qml/Main.qml"))
        .qt_module("Quick")
        .files(["src/bridge.rs"]);
    // SAFETY: only add the project's header search path. Keep all Qt compiler and ABI flags.
    unsafe {
        module.cc_builder(|cc| {
            cc.include("src");
        })
    }
    .build();
}
