mod bridge;
mod capture;
mod codex;
mod desktop;
mod host;
mod shortcuts;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};
use std::sync::OnceLock;
use tokio::runtime::Runtime;

fn runtime() -> &'static Runtime {
    static RUNTIME: OnceLock<Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("Tokio")
    })
}
fn main() {
    let mut app = QGuiApplication::new();
    app.pin_mut()
        .set_application_name(&"otacon-screen-assistant".into());
    app.pin_mut().set_organization_name(&"Otacon".into());
    QGuiApplication::set_desktop_file_name(&host::APP_ID.into());
    let mut engine = QQmlApplicationEngine::new();
    engine
        .pin_mut()
        .on_object_creation_failed(|_, _| {
            std::process::exit(1);
        })
        .release();
    engine
        .pin_mut()
        .load(&QUrl::from("qrc:/qt/qml/Otacon/qml/Main.qml"));
    app.pin_mut().exec();
}

#[cfg(test)]
#[path = "../tests/qml_flow.rs"]
mod qml_flow;
