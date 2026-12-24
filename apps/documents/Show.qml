import QtQuick
import Nakar.Parts

// Presentation mode: one page at a time, fullscreen on black. Click or -> for next; right-click or <- for previous;
// B blacks out the screen; moving the mouse briefly shows progress.
Rectangle {
    id: show
    required property var app
    readonly property var doc: app.doc
    readonly property int page: app.showPage
    readonly property var size: doc.sizes[page] || [4, 3]
    visible: app.showing
    color: "#000000"; z: 700
    property bool awake: false
    property int turn: 0                         // which of the two images is active, so one page cross-fades into the next
    property int job: 0
    onPageChanged: paint()
    onVisibleChanged: { if (visible) { one.source = two.source = ""; paint(); } }
    onWidthChanged: if (visible) again.restart()
    Timer { id: again; interval: 120; onTriggered: show.paint() }
    function paint() {
        if (!visible || width < 10 || !doc.pages) return;
        const k = Math.min(width / size[0], height / size[1]), w = Math.round(size[0] * k * Screen.devicePixelRatio);
        if (job) doc.drop(job);
        const mine = job = doc.ask("paint", { page: page, w: w, night: false }, r => { if (mine !== show.job) return; show.job = 0; if (!r.ok) return; const next = show.turn ? one : two; next.source = Format.url(r.file); });
        // preload the next page for instant switching
        if (page + 1 < doc.pages) doc.ask("paint", { page: page + 1, w: w, low: true }, null);
    }
    component Slide: Image { anchors.fill: parent; fillMode: Image.PreserveAspectFit; asynchronous: true; cache: false; smooth: true; Behavior on opacity { NumberAnimation { duration: Theme.plain ? 0 : 180 } } }
    Slide { id: one; opacity: show.turn ? 0 : 1; onStatusChanged: if (status === Image.Ready) show.turn = 0 }
    Slide { id: two; opacity: show.turn ? 1 : 0; onStatusChanged: if (status === Image.Ready) show.turn = 1 }
    Rectangle { anchors.fill: parent; color: "#000000"; visible: show.app.showBlack }
    MouseArea {
        anchors.fill: parent; hoverEnabled: true; acceptedButtons: Qt.LeftButton | Qt.RightButton; cursorShape: show.awake ? Qt.ArrowCursor : Qt.BlankCursor
        property real px: -1
        onPositionChanged: ev => { if (px >= 0 && Math.abs(ev.x - px) > 1) { show.awake = true; rest.restart(); } px = ev.x; }
        onClicked: ev => show.app.showStep(ev.button === Qt.RightButton ? -1 : 1)
        onWheel: ev => show.app.showStep(ev.angleDelta.y < 0 ? 1 : -1)
    }
    Timer { id: rest; interval: 1800; onTriggered: show.awake = false }
    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter; anchors.bottom: parent.bottom; anchors.bottomMargin: 24
        width: tag.implicitWidth + 32; height: 36; radius: Theme.angular ? 0 : 18; color: Qt.rgba(0, 0, 0, 0.7); border.width: 1; border.color: Qt.rgba(1, 1, 1, 0.2)
        opacity: show.awake ? 1 : 0; visible: opacity > 0; Behavior on opacity { NumberAnimation { duration: 160 } }
        Text { id: tag; anchors.centerIn: parent; text: qsTr("%1 of %2   ·   Esc to exit").arg(show.page + 1).arg(show.doc.pages); color: "#ffffff"; font.family: Theme.ui; font.pixelSize: 13 }
    }
}
