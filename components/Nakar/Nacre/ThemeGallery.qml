// Reusable gallery of themes and wallpapers with live preview (light, dark, auto, and wallpaper rotation).
// Importable from the desktop, settings, and Welcome (`import Nakar.Nacre` -> `ThemeGallery`).
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts

Column {
    id: root
    property string bin: Quickshell.env("NAKAR_BIN") || "nakar"
    property bool showRotation: true
    property bool showMode: true

    property var themes: []
    property string activeTheme: ""
    property string previewTheme: ""
    property string mode: "light"          // claro | oscuro | auto
    property bool previewDark: Theme.dark
    property bool rotateEnabled: false
    property int rotateMinutes: 30

    signal themeApplied(string path)
    signal modeApplied(string mode)

    readonly property var selectedMeta: {
        const p = previewTheme || activeTheme
        return themes.find(t => t.path === p) || themes[0] || null
    }

    spacing: 16
    Component.onCompleted: reload()

    function reload() {
        listProc.running = false
        listProc.running = true
    }

    function applyTheme(path) {
        if (!path) return
        activeTheme = path
        previewTheme = path
        Quickshell.execDetached([bin, "desktop", "themes", "apply", path])
        themeApplied(path)
    }

    function setMode(m) {
        mode = m
        if (m === "dark") previewDark = true
        else if (m === "light") previewDark = false
        Quickshell.execDetached([bin, "mode", m])
        modeApplied(m)
    }

    function setRotation(enabled, minutes) {
        rotateEnabled = enabled
        rotateMinutes = minutes
        Quickshell.execDetached([bin, "desktop", "themes", "rotation", enabled ? "--on" : "--off", "--minutes", String(minutes)])
    }

    Process {
        id: listProc
        command: [root.bin, "desktop", "themes", "list"]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const r = JSON.parse(text)
                    if (r.ok) {
                        root.themes = r.themes || []
                        root.activeTheme = r.activeTheme || ""
                        if (!root.previewTheme) root.previewTheme = root.activeTheme
                        root.mode = r.mode || "light"
                        root.previewDark = r.dark === true
                        root.rotateEnabled = r.rotateEnabled === true
                        root.rotateMinutes = r.rotateMinutes || 30
                    }
                } catch (e) {}
            }
        }
    }

    // ── light / dark / auto mode ──
    Item {
        visible: root.showMode
        width: parent.width; height: 40
        objectName: "row"
        Say { anchors { left: parent.left; verticalCenter: parent.verticalCenter } title: true; size: 16; text: qsTr("Look & feel") }
        Segments {
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            even: true; pad: 12
            current: root.mode
            options: [
                { id: "light", label: qsTr("Light") },
                { id: "dark", label: qsTr("Dark") },
                { id: "auto", label: qsTr("Automatic") }
            ]
            onPicked: id => root.setMode(id)
        }
    }

    // ── theme grid with interactive miniature preview ──
    Columns { id: themeCols; width: root.width; want: root.themes.length <= 1 ? root.width : 220; least: 1 }

    Item {
        width: parent.width
        height: themeCols.tall(root.themes.length, 168, 1)
        Repeater {
            model: root.themes
            Item {
                id: card
                required property var modelData
                required property int index
                readonly property bool isActive: modelData.path === root.activeTheme
                readonly property bool isPreview: modelData.path === (root.previewTheme || root.activeTheme)
                readonly property var cols: (root.previewDark && modelData.hasDark) ? modelData.darkColors : modelData.lightColors
                readonly property string wp: (root.previewDark && modelData.wallpaperNight) ? modelData.wallpaperNight : modelData.wallpaper
                readonly property int r: Math.min(12, Math.round((modelData.radius || 16) * 0.5))

                x: themeCols.cellX(index, 1)
                y: themeCols.cellY(index, 168, 1)
                width: themeCols.w
                height: 168

                Slab {
                    anchors.fill: parent
                    hot: cardMa.containsMouse
                    picked: card.isActive || card.isPreview
                }

                // Real mini desktop with wallpaper, islands, window, and dock
                Rectangle {
                    id: previewBox
                    anchors { left: parent.left; right: parent.right; top: parent.top; margins: 12 }
                    height: 108
                    radius: Math.max(6, card.r)
                    clip: true
                    color: card.cols.surface || "#1c1c1f"

                    Image {
                        anchors.fill: parent
                        source: card.wp
                        fillMode: Image.PreserveAspectCrop
                        asynchronous: true
                    }
                    // Miniature top bar
                    Row {
                        anchors { left: parent.left; right: parent.right; top: parent.top; margins: 6 }
                        spacing: 6
                        Rectangle { width: 34; height: 10; radius: card.modelData.angular ? 0 : 5; color: Qt.alpha(card.cols.surface, 0.88) }
                        Item { width: Math.max(4, parent.width - 110); height: 1 }
                        Rectangle { width: 32; height: 10; radius: card.modelData.angular ? 0 : 5; color: Qt.alpha(card.cols.surface, 0.88) }
                        Rectangle { width: 32; height: 10; radius: card.modelData.angular ? 0 : 5; color: Qt.alpha(card.cols.surface, 0.88) }
                    }
                    // Miniature window
                    Rectangle {
                        anchors.centerIn: parent
                        width: parent.width * 0.58; height: 48
                        radius: card.modelData.angular ? 0 : Math.min(10, card.r)
                        color: Qt.alpha(card.cols.raised, 0.94)
                        border { width: 1; color: Qt.alpha(card.cols.text, 0.16) }
                        Rectangle { x: 8; y: 8; width: parent.width * 0.45; height: 6; radius: 3; color: Qt.alpha(card.cols.text, 0.72) }
                        Rectangle { x: 8; y: 20; width: parent.width * 0.72; height: 5; radius: 2.5; color: Qt.alpha(card.cols.muted, 0.5) }
                        Rectangle { anchors { right: parent.right; bottom: parent.bottom; margins: 8 } width: 28; height: 10; radius: card.modelData.angular ? 0 : 5; color: card.cols.accent }
                    }
                    // Miniature dock
                    Rectangle {
                        anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 6 }
                        width: 72; height: 14; radius: card.modelData.angular ? 0 : 7
                        color: Qt.alpha(card.cols.surface, 0.88)
                    }
                }

                Item {
                    anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 12; rightMargin: 12; bottomMargin: 10 }
                    height: 32
                    Say {
                        anchors { left: parent.left; right: applyBtn.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
                        strong: 640; size: 14
                        text: card.modelData.name
                    }
                    RoundButton {
                        id: applyBtn
                        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                        size: 28
                        filled: card.isActive
                        soft: !card.isActive
                        label: card.isActive ? qsTr("Active") : qsTr("Use")
                        onClicked: root.applyTheme(card.modelData.path)
                    }
                }

                MouseArea {
                    id: cardMa
                    anchors { left: parent.left; right: parent.right; top: parent.top; bottom: parent.bottom; bottomMargin: 42 }
                    hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                    onClicked: root.previewTheme = card.modelData.path
                }
            }
        }
    }

    // ── automatic wallpaper rotation ──
    Section {
        visible: root.showRotation
        width: parent.width
        title: qsTr("Wallpaper rotation")
        Toggle {
            text: qsTr("Change wallpaper automatically")
            hint: qsTr("Cycles through the theme wallpapers or your folder")
            on: root.rotateEnabled
            onToggled: root.setRotation(!root.rotateEnabled, root.rotateMinutes)
        }
        FieldRow {
            visible: root.rotateEnabled
            text: qsTr("How often")
            Segments {
                even: true; pad: 10
                current: String(root.rotateMinutes)
                options: [
                    { id: "15", label: "15 min" },
                    { id: "30", label: "30 min" },
                    { id: "60", label: "1 h" },
                    { id: "180", label: "3 h" }
                ]
                onPicked: id => root.setRotation(true, Number(id))
            }
        }
    }
}
