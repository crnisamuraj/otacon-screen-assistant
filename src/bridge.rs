#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
        include!("native.h");
        #[rust_name = "copy_capture"]
        fn copyCapture(path: &QString) -> bool;
    }
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, busy)]
        #[qproperty(bool, cancellable)]
        #[qproperty(bool, listening)]
        #[qproperty(QString, shortcut)]
        #[qproperty(QString, status)]
        #[qproperty(QString, answer)]
        #[qproperty(QString, thread)]
        #[qproperty(QUrl, preview)]
        type Assistant = super::AssistantRust;

        #[qinvokable]
        fn capture(self: Pin<&mut Assistant>);
        #[qinvokable]
        fn sample(self: Pin<&mut Assistant>);
        #[qinvokable]
        fn analyze(self: Pin<&mut Assistant>, prompt: &QString, thread: &QString);
        #[qinvokable]
        fn handoff(self: Pin<&mut Assistant>, link: &QString);
        #[qinvokable]
        fn cancel(self: Pin<&mut Assistant>);
        #[qinvokable]
        fn reset(self: Pin<&mut Assistant>);
        #[qinvokable]
        fn discard(self: Pin<&mut Assistant>);
        #[qinvokable]
        fn bind(self: Pin<&mut Assistant>);
        #[qsignal]
        fn activated(self: Pin<&mut Assistant>);
        #[qsignal]
        fn captured(self: Pin<&mut Assistant>, success: bool);
    }
    impl cxx_qt::Threading for Assistant {}
}

use crate::{
    capture::{Capture, Workspace},
    codex, desktop, runtime, shortcuts,
};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QString, QUrl};
use std::{pin::Pin, sync::Arc};
use tokio::sync::oneshot;

pub struct AssistantRust {
    busy: bool,
    cancellable: bool,
    listening: bool,
    shortcut: QString,
    status: QString,
    answer: QString,
    thread: QString,
    preview: QUrl,
    work: Option<Arc<Workspace>>,
    shot: Option<Arc<Capture>>,
    stop: Option<oneshot::Sender<()>>,
}
impl Default for AssistantRust {
    fn default() -> Self {
        Self {
            busy: false,
            cancellable: false,
            listening: false,
            shortcut: "Set up shortcut".into(),
            status: "Ready".into(),
            answer: QString::default(),
            thread: QString::default(),
            preview: QUrl::default(),
            work: None,
            shot: None,
            stop: None,
        }
    }
}

impl ffi::Assistant {
    fn workspace(mut self: Pin<&mut Self>) -> Option<Arc<Workspace>> {
        if self.work.is_none() {
            match Workspace::new() {
                Ok(work) => self.as_mut().rust_mut().work = Some(work),
                Err(_) => {
                    self.set_status("The temporary directory is unavailable.".into());
                    return None;
                }
            }
        }
        self.work.clone()
    }
    fn show_capture(mut self: Pin<&mut Self>, shot: Capture) {
        let path = QString::from(shot.path().to_string_lossy().as_ref());
        self.as_mut().rust_mut().shot = Some(Arc::new(shot));
        self.as_mut().set_preview(QUrl::from_local_file(&path));
        self.set_status("Capture ready to preview.".into());
    }
    fn capture(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().discard();
        let Some(work) = self.as_mut().workspace() else {
            self.captured(false);
            return;
        };
        self.as_mut().set_busy(true);
        self.as_mut()
            .set_status("Select a region in Spectacle.".into());
        let handle = self.qt_thread();
        runtime().spawn(async move {
            let result = Capture::region(&work).await;
            let _ = handle.queue(move |mut this| {
                this.as_mut().set_busy(false);
                let success = matches!(result, Ok(Some(_)));
                match result {
                    Ok(Some(shot)) => this.as_mut().show_capture(shot),
                    Ok(None) => this.as_mut().set_status("Capture canceled.".into()),
                    Err(e) => this.as_mut().set_status(e.to_string().into()),
                }
                this.captured(success);
            });
        });
    }
    fn sample(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        let Some(work) = self.as_mut().workspace() else {
            return;
        };
        match Capture::sample(&work) {
            Ok(shot) => self.show_capture(shot),
            Err(_) => self.set_status("The sample image is unavailable.".into()),
        }
    }
    fn reset(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_thread(QString::default());
        self.as_mut().set_answer(QString::default());
        self.set_status("New chat".into());
    }
    fn discard(mut self: Pin<&mut Self>) {
        if *self.busy() {
            return;
        }
        self.as_mut().set_preview(QUrl::default());
        self.rust_mut().shot = None;
    }
    fn analyze(mut self: Pin<&mut Self>, prompt: &QString, thread: &QString) {
        if *self.busy() {
            return;
        }
        let Some(work) = self.as_mut().workspace() else {
            return;
        };
        let shot = self.shot.clone();
        let prompt = prompt.to_string();
        let thread = thread.to_string();
        let target = if thread.trim().is_empty() {
            None
        } else {
            match codex::Route::decode(thread.trim()) {
                Ok(id) => Some(id),
                Err(_) => {
                    self.set_status("Invalid Codex chat ID.".into());
                    return;
                }
            }
        };
        if shot.is_none() && (prompt.trim().is_empty() || target.is_none()) {
            self.set_status("Select a region or ask a question in an existing chat.".into());
            return;
        }
        let question = if prompt.trim().is_empty() {
            "Explain the selected content and say if you need more context.".into()
        } else {
            prompt
        };
        let (stop, cancel) = oneshot::channel();
        self.as_mut().rust_mut().stop = Some(stop);
        self.as_mut().set_busy(true);
        self.as_mut().set_cancellable(true);
        self.as_mut().set_status("Connecting to Codex…".into());
        self.as_mut().set_answer(QString::default());
        let handle = self.qt_thread();
        runtime().spawn(async move {
            let path = shot.as_ref().map(|s| s.path());
            let result = codex::analyze(
                work.path(),
                target,
                path.as_deref(),
                &question,
                cancel,
                |event| {
                    let _ = handle.queue(move |mut this| match event {
                        codex::Update::Thread(id) => {
                            this.as_mut().set_thread(id.encode().into());
                            this.set_status("Waiting for Codex…".into());
                        }
                        codex::Update::Text(s) => {
                            let mut buf = this.answer().to_string();
                            buf.push_str(&s);
                            this.set_answer(buf.into());
                        }
                    });
                },
            )
            .await;
            let _ = handle.queue(move |mut this| {
                this.as_mut().rust_mut().stop = None;
                this.as_mut().set_cancellable(false);
                this.as_mut().set_busy(false);
                this.as_mut().discard();
                this.set_status(match result {
                    Ok(codex::Completion::Answered) => "Response complete.".into(),
                    Ok(codex::Completion::Interrupted) => "Request canceled.".into(),
                    Err(e) => e.to_string().into(),
                });
            });
        });
    }
    fn cancel(mut self: Pin<&mut Self>) {
        if let Some(stop) = self.as_mut().rust_mut().stop.take() {
            let _ = stop.send(());
            self.as_mut().set_cancellable(false);
            self.set_status("Canceling request…".into());
        }
    }
    fn handoff(mut self: Pin<&mut Self>, link: &QString) {
        if *self.busy() {
            return;
        }
        let Some(shot) = self.shot.clone() else {
            self.set_status("Select an image first.".into());
            return;
        };
        let target = match desktop::target(&link.to_string()) {
            Ok(t) => t,
            Err(e) => {
                self.set_status(e.to_string().into());
                return;
            }
        };
        if !ffi::copy_capture(&shot.path().to_string_lossy().as_ref().into()) {
            self.set_status("Could not copy the image.".into());
            return;
        }
        self.as_mut().discard();
        self.as_mut().set_busy(true);
        self.as_mut()
            .set_status("Image copied. Opening ChatGPT Desktop…".into());
        let handle = self.qt_thread();
        runtime().spawn(async move {
            let result = desktop::open(target).await;
            let _ = handle.queue(move |mut this| {
                this.as_mut().set_busy(false);
                this.set_status(
                    if result.is_ok() {
                        "Ready to paste. Check the chat, then press Ctrl+V."
                    } else {
                        "Image copied. Open ChatGPT Desktop and choose a chat."
                    }
                    .into(),
                );
            });
        });
    }
    fn bind(mut self: Pin<&mut Self>) {
        if *self.listening() {
            return;
        }
        self.as_mut().set_listening(true);
        self.as_mut().set_shortcut("Setting up shortcut…".into());
        let handle = self.qt_thread();
        runtime().spawn(async move {
            let result = shortcuts::listen(
                |msg| {
                    let _ = handle.queue(move |this| this.set_shortcut(msg.into()));
                },
                || {
                    let _ = handle.queue(|this| this.activated());
                },
            )
            .await;
            if let Err(e) = result {
                let _ = handle.queue(move |mut this| {
                    this.as_mut().set_listening(false);
                    this.as_mut().set_shortcut("Set up shortcut".into());
                    this.set_status(format!("GlobalShortcuts · {e}").into());
                });
            }
        });
    }
}
