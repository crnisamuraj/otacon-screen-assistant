use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn desktop_flow_in_isolation() {
    let tmp = tempfile::tempdir().unwrap();
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    fs::write(
        tmp.path().join("sample.png"),
        include_bytes!("../assets/test-card.png"),
    )
    .unwrap();
    for cmd in ["codex", "spectacle", "gtk-launch"] {
        let file = tmp.path().join(cmd);
        fs::copy(fixture.join("fixture.py"), &file).unwrap();
        fs::set_permissions(file, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "qml_flow::qml_child", "--ignored", "--nocapture"])
        .env("HOME", tmp.path())
        .env("CODEX_HOME", tmp.path().join("codex-config"))
        .env("XDG_CONFIG_HOME", tmp.path())
        .env("XDG_RUNTIME_DIR", tmp.path())
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("QT_QUICK_BACKEND", "software")
        .env("PATH", format!("{}:/usr/bin", tmp.path().display()))
        .env("OTACON_FIXTURE_DIR", tmp.path())
        .current_dir(tmp.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(tmp.path().join("launch")).unwrap(),
        "chatgpt codex://threads/00000000-0000-4000-8000-000000000001"
    );
    let actions = fs::read_to_string(tmp.path().join("actions")).unwrap();
    assert_eq!(actions.lines().filter(|s| *s == "turn/start").count(), 2);
    assert!(actions.lines().any(|s| s == "turn/interrupt"));
    assert!(actions.lines().any(|s| s == "thread/resume"));
    assert!(
        fs::read_dir(tmp.path().join("otacon-screen-assistant"))
            .unwrap()
            .flatten()
            .all(|f| { !f.file_name().to_string_lossy().starts_with("session-") })
    );
}

#[test]
#[ignore = "Run via desktop_flow_in_isolation with isolated clipboard and fake processes"]
fn qml_child() {
    assert!(std::env::var_os("OTACON_FIXTURE_DIR").is_some());
    let mut app = QGuiApplication::new();
    app.pin_mut().set_organization_name(&"OtaconTest".into());
    app.pin_mut().set_application_name(&"QtFlow".into());
    let mut engine = QQmlApplicationEngine::new();
    engine
        .pin_mut()
        .on_object_creation_failed(|_, _| std::process::exit(2))
        .release();
    let path = format!("{}/tests/Flow.qml", env!("CARGO_MANIFEST_DIR"));
    engine
        .pin_mut()
        .load(&QUrl::from_local_file(&QString::from(path)));
    assert_eq!(app.pin_mut().exec(), 0);
}
