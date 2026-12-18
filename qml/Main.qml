import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtCore
import Otacon

ApplicationWindow {
    id: root
    width: 620
    height: 680
    minimumWidth: 400
    minimumHeight: 540
    visible: true
    title: "Otacon Screen Assistant"
    color: palette.window
    property bool choosing: false
    readonly property bool locked: engine.busy || choosing
    readonly property bool hasImage: engine.preview.toString().length > 0
    readonly property bool codexMode: destination.currentIndex === 0

    Settings {
        id: prefs
        property int backend: 0
        property string threadId: ""
        property string desktopLink: ""
        property bool autoAnalyze: false
        property bool useShortcut: false
    }
    function captureRegion() {
        if (locked) return
        choosing = true
        hide()
        settle.start()
    }
    Timer {
        id: settle
        interval: 180
        onTriggered: engine.capture()
    }
    Assistant {
        id: engine
        objectName: "assistant"
        onActivated: root.captureRegion()
        onListeningChanged: if (!listening) prefs.useShortcut = false
        onCaptured: function(success) {
            root.choosing = false
            root.showNormal()
            root.requestActivate()
            if (success && root.codexMode && prefs.autoAnalyze)
                engine.analyze(question.text, prefs.threadId)
        }
        onThreadChanged: if (thread.length) prefs.threadId = thread
        Component.onCompleted: if (prefs.useShortcut) bind()
    }
    Shortcut { sequence: "Ctrl+Return"; enabled: submit.enabled; onActivated: submit.clicked() }
    ColumnLayout {
        anchors.fill: parent
        anchors.margins: 20
        spacing: 10
        RowLayout {
            Layout.fillWidth: true
            Label { text: "Otacon"; font.pixelSize: 26; font.bold: true; Layout.fillWidth: true }
            Button {
                text: engine.shortcut
                enabled: !engine.listening && !root.locked
                onClicked: { prefs.useShortcut = true; engine.bind() }
            }
        }
        RowLayout {
            Layout.fillWidth: true
            Label { text: "Odredište" }
            ComboBox {
                id: destination
                Layout.fillWidth: true
                enabled: !root.locked
                model: ["Codex", "ChatGPT Desktop"]
                currentIndex: prefs.backend
                onActivated: prefs.backend = currentIndex
            }
        }
        RowLayout {
            visible: root.codexMode
            Layout.fillWidth: true
            Label {
                Layout.fillWidth: true
                text: prefs.threadId ? "Razgovor · " + prefs.threadId.split("#")[0] : "Novi Codex razgovor"
                elide: Text.ElideMiddle
                ToolTip.visible: hover.hovered && prefs.threadId.length > 0
                ToolTip.text: prefs.threadId.split("#")[0]
                HoverHandler { id: hover }
            }
            Button {
                text: "Novi razgovor"
                enabled: !root.locked && prefs.threadId.length > 0
                onClicked: { prefs.threadId = ""; engine.reset(); question.clear() }
            }
        }
        TextField {
            id: desktopLink
            visible: !root.codexMode
            Layout.fillWidth: true
            enabled: !root.locked
            placeholderText: "Link lokalnog razgovora ili prazno za ručni izbor"
            text: prefs.desktopLink
            onTextEdited: prefs.desktopLink = text
            Accessible.name: "Odredišni razgovor u ChatGPT Desktop aplikaciji"
        }
        Frame {
            Layout.fillWidth: true
            Layout.preferredHeight: root.hasImage ? 134 : 66
            RowLayout {
                anchors.fill: parent
                Image {
                    visible: root.hasImage
                    Layout.preferredWidth: 130
                    Layout.fillHeight: true
                    source: engine.preview
                    fillMode: Image.PreserveAspectFit
                    cache: false
                    sourceSize.width: 260
                    Accessible.name: "Pregled snimka"
                }
                Button { text: root.hasImage ? "Novi region" : "Izaberi region"; enabled: !root.locked; onClicked: root.captureRegion() }
                Item { Layout.fillWidth: true }
                ToolButton {
                    text: root.hasImage ? "Ukloni" : "Probna slika"
                    enabled: !root.locked
                    onClicked: root.hasImage ? engine.discard() : engine.sample()
                }
            }
        }
        CheckBox {
            visible: root.codexMode
            enabled: !root.locked
            text: "Pošalji Codexu odmah posle izbora regiona"
            checked: prefs.autoAnalyze
            onToggled: prefs.autoAnalyze = checked
        }
        ScrollView {
            visible: root.codexMode
            Layout.fillWidth: true
            Layout.fillHeight: true
            TextArea {
                readOnly: true
                selectByMouse: true
                wrapMode: TextEdit.Wrap
                textFormat: TextEdit.PlainText
                text: engine.answer
                placeholderText: "Odgovor iz Codexa"
                Accessible.name: "Odgovor"
            }
        }
        TextField {
            id: question
            visible: root.codexMode
            Layout.fillWidth: true
            enabled: !root.locked
            placeholderText: "Pitanje · opciono uz snimak"
            onAccepted: if (submit.enabled) submit.clicked()
        }
        Label {
            Layout.fillWidth: true
            visible: !root.codexMode
            wrapMode: Text.Wrap
            text: "Otacon kopira samo izabranu sliku. U ChatGPT Desktop aplikaciji proveri razgovor i nalepi je sa Ctrl+V."
        }
        Item { Layout.fillHeight: true; visible: !root.codexMode }
        Label {
            Layout.fillWidth: true
            wrapMode: Text.WrapAnywhere
            textFormat: Text.PlainText
            text: engine.status
            Accessible.name: "Status"
        }
        RowLayout {
            Layout.fillWidth: true
            BusyIndicator { running: engine.busy; visible: running; Layout.preferredWidth: 28; Layout.preferredHeight: 28 }
            Button { visible: engine.cancellable; text: "Prekini"; onClicked: engine.cancel() }
            Item { Layout.fillWidth: true }
            Button {
                id: submit
                highlighted: true
                text: root.codexMode ? "Pošalji Codexu" : "Kopiraj i otvori ChatGPT"
                enabled: !root.locked && (root.hasImage || (root.codexMode && prefs.threadId.length > 0 && question.text.trim().length > 0))
                onClicked: {
                    if (root.codexMode) engine.analyze(question.text, prefs.threadId)
                    else engine.handoff(desktopLink.text)
                }
            }
        }
    }
}
