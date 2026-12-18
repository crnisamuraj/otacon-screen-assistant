import QtQuick
import Otacon

Main {
    id: root
    property int stage: 0
    property var backend
    property string route
    property string target: "codex://threads/00000000-0000-4000-8000-000000000001"
    function check(ok, msg) {
        if (!ok) { console.error("Test failed", msg); Qt.exit(2); throw Error(msg) }
    }
    Timer {
        interval: 15000; running: true
        onTriggered: { console.error("Timed out at stage", root.stage); Qt.exit(3) }
    }
    Timer {
        interval: 40; running: true; repeat: true
        onTriggered: {
            switch (root.stage) {
            case 0:
                for (let o of root.contentData) {
                    if (o.objectName === "assistant") root.backend = o
                }
                root.check(root.backend, "controller")
                root.captureRegion()
                break
            case 1:
                if (root.choosing) return
                root.check(root.visible && root.hasImage, "capture restored preview")
                root.backend.analyze("Explain this", "")
                root.backend.analyze("Duplicate submission", "")
                break
            case 2:
                if (root.backend.busy) return
                root.check(root.backend.answer === "Sample response" && !root.hasImage, "stream and cleanup: " + root.backend.status)
                root.route = root.backend.thread
                root.backend.analyze("Cancel this test", root.route)
                break
            case 3:
                if (root.backend.answer !== "Sample response") return
                root.backend.cancel()
                break
            case 4:
                if (root.backend.busy) return
                root.check(root.backend.status.indexOf("Request canceled.") >= 0, "interrupt")
                root.backend.sample()
                root.backend.handoff("https://example.invalid")
                root.check(root.hasImage && !root.backend.busy, "invalid desktop target")
                root.backend.handoff(root.target)
                break
            case 5:
                if (root.backend.busy) return
                root.check(root.backend.status.indexOf("Ready to paste.") >= 0 && !root.hasImage, "clipboard handoff")
                Qt.exit(0)
                break
            }
            root.stage++
        }
    }
}
