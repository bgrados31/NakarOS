// Panels and notifications when the theme does not draw them: control center, day, session, clipboard… That way no theme
// leaves anyone without Wi-Fi or shut down. A theme owns them via an expanding bar ("reach") or "panels" (true, or the list of newer ones: "letter", "nook", "project").
import QtQuick
import Quickshell
import Quickshell.Wayland
import Nakar.Parts
import Nakar.Panels

PanelWindow {
    id: root
    required property var nakar
    readonly property bool active: !nakar.theme.entry && !nakar.theme.ownPanels
    // Newer ones: if the theme draws its own but says nothing about these, they appear here
    readonly property bool spare: !nakar.theme.entry && newer.includes(nakar.panel) && !nakar.theme.drawnPanels.includes(nakar.panel)
    readonly property var newer: ["letter", "nook"]
    readonly property var drawn: nakar.theme.draws      // the ones a theme draws while leaving us the rest
    readonly property string panel: (active || spare) && !drawn.includes(nakar.panel) ? nakar.panel : nakar.aside
    readonly property var fresh: active && !drawn.includes("notices") && panel === "" && !nakar.launcherOpen ? nakar.notices.fresh : []
    readonly property var c: nakar.theme.colors
    readonly property var signals: ({sound: c.text, brightness: "#e8a33d", charge: nakar.mode.dark ? "#3ecf83" : "#1f9d57", network: nakar.mode.dark ? "#4db1ff" : "#0a7fd1", music: c.accent, error: "#e5484d"})
    property bool answering: false
    function close() { nakar.panel = ""; nakar.aside = "" }
    visible: panel !== "" || fresh.length > 0
    color: "transparent"
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Normal
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: panel !== "" || answering ? WlrKeyboardFocus.Exclusive : WlrKeyboardFocus.None
    mask: Region { item: root.panel !== "" ? all : notes }
    Shortcut { sequence: "Escape"; enabled: root.panel !== ""; onActivated: root.close() }

    component Sheet: Rectangle {
        radius: Math.max(14, root.nakar.theme.radius); color: root.c.surface
        border { width: 1; color: root.c.line }
    }
    Item { id: all; anchors.fill: parent }
    MouseArea { anchors.fill: parent; enabled: root.panel !== ""; onClicked: root.close() }

    Sheet {
        id: sheet
        readonly property bool low: root.nakar.theme.layout("bar").size === 0 && root.nakar.theme.layout("dock").edge === "bottom"
        readonly property real wide: ({control: 408, window: 344, today: 760, background: 720, session: 560, clipboard: 480, emojis: 480, letter: 600, nook: 640, project: 600})[root.panel] ?? 420
        visible: root.panel !== ""
        width: Math.min(wide, root.width - 32); height: body.tall + 40
        // Computer controls in their corner; everything else in the center
        x: root.panel === "control" || root.panel === "today" ? root.width - width - 16 : root.panel === "window" ? 16 : Math.round((root.width - width) / 2)
        y: root.panel === "session" || root.panel === "project" ? Math.round((root.height - height) / 2) : low ? root.height - height - 16 : 16
        PanelSheet {
            id: body
            open: root.panel !== ""; margin: 20; wide: sheet.width - 40; limit: root.height - 72
            piece: ({control: control, window: window, clipboard: clipboard, emojis: emojis, capture: capture, background: background, session: session, letter: letter, nook: nook, project: project})[root.panel] ?? today
        }
    }
    Component { id: control; Control { nakar: root.nakar; signals: root.signals } }
    Component { id: window; WindowPanel { nakar: root.nakar } }
    Component { id: today; Today { nakar: root.nakar } }
    Component { id: clipboard; Clipboard { nakar: root.nakar } }
    Component { id: emojis; Emojis { nakar: root.nakar } }
    Component { id: capture; CapturePanel { nakar: root.nakar } }
    Component { id: background; Background { nakar: root.nakar } }
    Component { id: session; Session { nakar: root.nakar } }
    Component { id: letter; Letter { nakar: root.nakar } }
    Component { id: nook; Nook { nakar: root.nakar } }
    Component { id: project; Project { nakar: root.nakar } }

    Sheet {
        id: notes
        readonly property string pos: root.nakar.notices.position
        visible: root.fresh.length > 0
        width: Math.min(420, root.width - 32); height: visible ? pile.implicitHeight + 16 : 0
        x: pos.endsWith("Left") ? 16 : pos === "topCenter" ? Math.round((root.width - width) / 2) : root.width - width - 16
        y: pos.startsWith("bottom") ? root.height - height - 16 : 16
        Column {
            id: pile
            x: 8; y: 8; width: parent.width - 16; spacing: 4
            Repeater { model: root.fresh; NoticeCard { required property var modelData; width: pile.width; nakar: root.nakar; it: modelData; brief: true; onWrites: on => root.answering = on } }
        }
        HoverHandler { onHoveredChanged: root.nakar.notices.held = hovered }
        onVisibleChanged: if (!visible) root.answering = false
    }
}
