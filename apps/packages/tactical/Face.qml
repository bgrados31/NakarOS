import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import Nakar.Files
import ".."

// Packages face in angular themes, modeled on a shop bundle: header above, contents below, and actions on the
// right. Single click opens a folder or selects a file. In a narrow window, the right side moves below.
Item {
    id: face
    required property var app
    readonly property alias page: page
    readonly property alias quick: quick
    readonly property Item behind: face
    readonly property bool flat: height < 460               // very short: without the header and with the action on the side, if it fits
    readonly property bool narrow: width < (flat ? 560 : 860)
    readonly property bool low: height < 600
    readonly property int margin: narrow ? 18 : 40
    readonly property bool paneled: app.making || app.mode === "open"
    readonly property int sideW: Math.min(320, Math.round((width - 2 * margin) * 0.46))
    readonly property int topY: flat ? 50 : banner.y + banner.height + (low ? 10 : 22)
    readonly property int sideH: !paneled ? 0 : narrow ? Math.round((height - topY) * (app.making ? 0.68 : flat ? 0.6 : 0.5)) : height - topY - 20
    readonly property real middleX: page.x + page.width / 2
    function toastY(h) { return height - h - (narrow && paneled ? sideH + 24 : 22); }
    function focusSearch(t) { page.find(t); }
    // single click: folders and packages open, everything else is selected
    function tapped(e) { if (app.mode === "home" || (e.isDir && app.mode === "open")) app.openEntry(e); else app.sel.toggle(e.path); }
    // Enter: enters the selected folder; otherwise, runs the plate action on the selection
    function enter() {
        if (app.mode === "home" || (app.mode === "open" && app.sel.one && app.sel.one.isDir)) return false;
        app.actions.act(app.making ? "create" : "extract");
        return true;
    }
    Connections { target: face.app.work; function onLastChanged() { const l = face.app.work.last; if (l) face.app.say(l.text); } }

    Rectangle { anchors.fill: parent; gradient: Gradient { GradientStop { position: 0; color: Theme.pageTop } GradientStop { position: 1; color: Theme.pageLow } } }
    Shape {
        anchors.fill: parent; opacity: 0.5
        ShapePath {
            strokeWidth: -1
            fillGradient: LinearGradient { x1: 0; y1: 0; x2: 0; y2: face.height * 0.6; GradientStop { position: 0; color: Qt.rgba(0.25, 0.33, 0.45, 0.35) } GradientStop { position: 1; color: "transparent" } }
            PathSvg { readonly property real c: face.width * 0.62; path: "M" + (c - 420) + " 360 L" + c + " 70 L" + (c + 420) + " 360 L" + (c + 330) + " 360 L" + c + " 150 L" + (c - 330) + " 360 Z" }
        }
    }
    Header {
        width: parent.width
        win: face.app; title: qsTr("Archives").toUpperCase(); back: face.app.mode !== "home"
        trail: (face.app.mode === "open" ? Format.pretty(face.app.pack.folder, face.app.homeDir) : face.app.mode === "make" && face.app.make.folder ? qsTr("New archive · %1").arg(Format.pretty(face.app.make.folder, face.app.homeDir)) : qsTr("Home")).toUpperCase()
        onBackClicked: face.app.actions.act("back"); onCloseClicked: Qt.quit()
    }
    Banner { id: banner; visible: !face.flat; app: face.app; x: face.margin; y: face.low ? 52 : 68; width: face.width - 2 * face.margin; compact: face.low }
    Contents {
        id: page
        app: face.app
        x: face.margin; y: face.topY
        width: face.width - 2 * face.margin - (face.narrow || !face.paneled ? 0 : face.sideW + 32)
        height: Math.max(0, face.height - y - (face.narrow && face.paneled ? face.sideH + 30 : 20))
    }
    Extract {
        visible: face.app.mode === "open" && !face.app.converting
        app: face.app; facts: !face.narrow && !face.low
        x: face.narrow ? face.margin : face.width - face.margin - width; y: face.height - height - (face.narrow ? 16 : 20)
        width: face.narrow ? face.width - 2 * face.margin : face.sideW; height: face.sideH
    }
    Create {
        visible: face.app.making
        app: face.app
        x: face.narrow ? face.margin : face.width - face.margin - width; y: face.height - height - (face.narrow ? 16 : 20)
        width: face.narrow ? face.width - 2 * face.margin : face.sideW; height: face.sideH
    }
    LookTactical { id: quick; app: face.app }
}
