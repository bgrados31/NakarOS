import QtQuick
import Nakar.Parts
import ".."

// Gallery face in angular themes: front page (Home) and viewer, with title on top (TitleMark), actions and folder
// thumbnails bottom-left (Actions), and primary button bottom-right.
Item {
    id: face
    required property var win
    readonly property alias stage: stage
    readonly property alias info: info
    readonly property alias front: front
    readonly property bool noteUp: showNote.up
    readonly property real toastY: 52
    function center() { actions.center(); }
    function wakeNote() { showNote.wake(); }
    // front-page keyboard shortcuts
    function key(k, mods) {
        if (!win.home) return false;
        if (k === Qt.Key_Left) front.step(-1);
        else if (k === Qt.Key_Right) front.step(1);
        else if (k === Qt.Key_Return || k === Qt.Key_Enter) front.openFeatured();
        else return false;
        return true;
    }
    Connections { target: win; function onCurChanged() { face.hint = ""; } }
    // responsive: a narrow (tiled) window shrinks the price box beside the folder strip, the arrows onto
    // the picture; the header gives way from the trail to the plate, the window buttons last
    // portrait (a turned monitor, a tall tile) stacks the same way: the picture takes the width
    readonly property bool portrait: height > width * 1.3
    readonly property bool narrow: width < 760 || portrait
    // and by height: under 640 px the keys line goes, under 520 the ACCIONES block (the folder strip and
    // the price box stay, side by side at the bottom), under 400 the strip too; the picture takes the room
    readonly property bool lowWin: height < 640
    readonly property bool shortWin: height < 520
    readonly property bool tinyWin: height < 400
    // a narrow or low window shrinks the price box to one line (no size), beside the folder strip, so
    // the picture or the video keeps the room
    readonly property bool smallBox: narrow || lowWin
    readonly property int margin: width < 760 ? 16 : 50
    readonly property color tier: win.cur && win.cur.video ? "#f5955b" : "#d1548d"   // the client's exclusive / premium tiers
    property string hint: ""

    Home { id: front; win: face.win; anchors.fill: parent; visible: win.home }

    // ── the viewer ──────────────────────────────────────────────────────────
    Item {
        id: viewer
        anchors.fill: parent
        visible: !win.home
        Backdrop { anchors.fill: parent; source: win.cur ? win.thumbFor(win.cur.path) : "" }
        TitleMark {
            win: face.win
            look: face
            visible: !win.full
            x: face.margin; y: 58; width: parent.width - 2 * face.margin
        }
        Stage {
            id: stage
            win: face.win
            controls: VideoControls { player: stage.player; audio: stage.audio }
            // the arrows sit in the margins while there is room for them, on the picture after that
            x: win.full ? 0 : face.width >= 1000 && !face.portrait && !face.lowWin ? Math.max(250, face.width * 0.17) : face.width >= 480 ? 100 : face.margin
            y: win.full ? 0 : face.tinyWin ? 106 : 124
            width: win.full ? face.width : face.width - 2 * x
            height: win.full ? face.height : Math.max(80, face.height - y - (face.narrow ? Math.max(actions.visible ? actions.height : 0, buy.visible ? buy.height : 0) + 50
                                                                         : face.tinyWin ? 24 : face.lowWin ? actions.height + 50 : 250))
        }
        // previous / next
        Repeater {
            model: [-1, 1]
            delegate: NavArrow {
                required property int modelData
                dir: modelData
                visible: win.items.length > 1 && !win.full && (!pushed || x > stage.x + 60)
                // in the margins, or over the picture's edges when the margins are too thin
                readonly property bool thin: stage.x < 78
                readonly property real place: dir < 0 ? (thin ? stage.x : stage.x - width - 24) : (thin ? stage.x + stage.width - width : stage.x + stage.width + 24)
                // with metadata open, "next" shifts to its left; if no room remains, use the keyboard arrows
                readonly property bool pushed: dir > 0 && info.visible && info.y + info.height > y - 10 && place + 54 > info.x
                inside: thin || pushed
                x: pushed ? info.x - width - 10 : place
                y: stage.y + (stage.height - height) / 2
                onClicked: win.go(dir)
            }
        }
        Actions {
            id: actions
            win: face.win
            look: face
            stage: stage
            visible: !win.full && !face.tinyWin
            x: face.margin + 1; anchors.bottom: parent.bottom; anchors.bottomMargin: 34
            stripMax: buy.x - x - (face.narrow ? 24 : 40)
        }
        // bottom right: the purchase edits a photo (Satty), equips a video as wallpaper
        MainButton {
            id: buy
            visible: !win.full && !!win.cur
            readonly property string action: win.isImage ? qsTr("Crop and draw").toUpperCase() : qsTr("Set as wallpaper").toUpperCase()
            // when small, action only; otherwise, size with action below
            text: face.smallBox ? action : [stage.resText, win.cur ? Format.human(win.cur.size) : ""].filter(t => t).join("  ·  ")
            label: face.smallBox ? "" : action
            iconSize: face.smallBox ? 12 : 14
            width: face.smallBox ? Math.min(contentWidth + 36, face.width - 2 * face.margin) : Math.max(280, contentWidth + 50)
            height: face.smallBox ? 40 : 56
            x: face.width - width - (face.narrow ? face.margin : 46)
            // in a very short window it moves up beside the title to leave height for the image
            y: face.tinyWin && !face.narrow ? 44
               : face.smallBox ? face.height - height - 34 : face.height - 178
            onClicked: win.isImage ? win.edit() : win.setWallpaper()
        }
        // PHOTO INFO, on the right over the picture
        InfoPanel {
            id: info
            win: face.win
            look: face
            x: face.width - width - (face.narrow ? face.margin : 46)
            y: win.full ? 18 : face.tinyWin ? 106 : 124
            maxH: (buy.visible && !face.narrow && buy.y > y ? buy.y - 16 : face.height - 24) - y
        }
    }

    Header {
        visible: !win.full
        width: parent.width
        win: face.win; title: qsTr("Gallery").toUpperCase()
        trail: win.home ? "▸  " + qsTr("Home").toUpperCase() : Format.trail(win.dir, win.homeDir)
        count: win.items.length && !win.home ? (win.index + 1) + " / " + win.items.length : ""
        back: win.fromHome && !win.home
        canFull: true
        onBackClicked: win.goHome()
        onFullClicked: win.toggleFull()
        onCloseClicked: Qt.quit()
    }
    TextButton {
        visible: win.full && !win.showing
        anchors.right: parent.right; anchors.top: parent.top; anchors.margins: 18
        text: qsTr("Exit full screen  ·  F")
        onClicked: win.toggleFull()
    }
    // the slideshow's plate at the bottom: where it is, the pace and the keys; a moment after each
    // change, for good while paused. The pointer hides when it rests (it never takes a click)
    Rectangle {
        id: showNote
        function wake() { noteTimer.restart(); }
        readonly property bool up: win.showing && (win.showPaused || noteTimer.running)
        visible: opacity > 0
        opacity: up ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 220 } }
        anchors.horizontalCenter: parent.horizontalCenter
        y: parent.height - height - 36
        // measured apart (TextMetrics): the texts' own width follows the plate's, which looped
        TextMetrics { id: topMetrics; font: noteTop.font; text: noteTop.text }
        TextMetrics { id: keysMetrics; font: noteKeys.font; text: noteKeys.text }
        width: Math.min(parent.width - 24, Math.max(topMetrics.advanceWidth, noteKeys.visible ? keysMetrics.advanceWidth : 0) + 48); height: noteCol.implicitHeight + 22
        color: Theme.navA(0.88); border.width: 1; border.color: Theme.lineA(0.14)
        Rectangle { width: parent.width; height: 2; color: win.showPaused ? Theme.cream : Theme.teal }
        Timer { id: noteTimer; interval: 2600 }
        Column {
            id: noteCol
            anchors.centerIn: parent
            width: parent.width - 24
            spacing: 4
            Text {
                id: noteTop
                width: parent.width; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight
                text: (win.showPaused ? qsTr("Paused").toUpperCase() : qsTr("Slideshow").toUpperCase()) + "  ·  " + (win.index + 1) + " / " + win.items.length
                      + (win.cur && win.cur.video ? "  ·  " + qsTr("full video").toUpperCase() : "  ·  " + qsTr("every %1 s").arg(win.slideSecs).toUpperCase())
                color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: 1.5
            }
            Text {
                id: noteKeys
                visible: !win.compact
                width: parent.width; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight
                text: qsTr("Space: pause  ·  ← →: previous / next  ·  ↑ ↓: faster / slower  ·  Esc: exit").toUpperCase()
                color: Theme.creamA(0.6); font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.DemiBold; font.letterSpacing: 1
            }
        }
    }
    MouseArea {
        anchors.fill: parent
        visible: win.showing
        acceptedButtons: Qt.NoButton
        hoverEnabled: true
        cursorShape: pointerRest.running ? Qt.ArrowCursor : Qt.BlankCursor
        onPositionChanged: pointerRest.restart()
        Timer { id: pointerRest; interval: 2000 }
    }
}
