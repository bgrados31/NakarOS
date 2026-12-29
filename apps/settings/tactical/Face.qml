import QtQuick
import Nakar.Parts
import Nakar.Nacre
import Nakar.Index
import ".."
import "../nacre"
import "../Menus.js" as Menus

// Settings in angular themes: the bar with the plate and the search, the rail with every page and, on the right, the page.
// The front page is its own (Home.qml); the others are the same ones as in the round face, whose parts take the angular shape by themselves.
Item {
    id: face
    required property var app
    readonly property Item behind: face
    readonly property bool slim: width < 620
    readonly property bool low: height < 380
    readonly property bool sided: width >= 820
    readonly property int side: sided ? 272 : 0
    readonly property int pad: width < 520 ? 14 : width < 900 ? 22 : 36
    readonly property real middleX: side + (width - side) / 2
    readonly property string group: Pages.groupForPage(app.pageId)
    function toastY(h) { return height - h - 24; }
    function focusSearch(t) { bar.focusSearch(t); }
    function clearSearch() { bar.clearSearch(); }

    Rectangle { anchors.fill: parent; gradient: Gradient { GradientStop { position: 0; color: Theme.pageTop } GradientStop { position: 1; color: Theme.pageLow } } }

    Flickable {
        id: scroll
        x: face.side; y: bar.height + notice.height; width: face.width - x; height: face.height - y
        clip: true; boundsBehavior: Flickable.StopAtBounds
        contentWidth: width; contentHeight: page.height + 2 * face.pad + (face.app.unsaved > 0 ? 48 + Theme.rim : 0)
        Connections {
            target: face.app
            function onPageIdChanged() { scroll.contentY = 0; }
            function onAnchorIdChanged() { if (face.app.pageId === "themes") scroll.contentY = 0; }
        }
        Loader {
            id: page
            y: face.pad; width: Math.min(1160, scroll.width - 2 * face.pad); x: Math.round((scroll.width - width) / 2)
            height: item ? item.implicitHeight : 0
            source: ({ home: "Home.qml", conn: "../nacre/PageConn.qml", media: "../nacre/PageMedia.qml", themes: "../nacre/PageThemes.qml", mascot: "../nacre/PageMascot.qml", look: "../nacre/PageLook.qml",
                input: "../nacre/PageInput.qml", appsPower: "../nacre/PageAppsPower.qml", system: "../nacre/PageSystem.qml" })[face.group] || ""
            onLoaded: { item.app = face.app; item.slim = Qt.binding(() => face.slim); item.low = Qt.binding(() => face.low); }
        }
    }
    Item { x: face.side; width: face.width - x; height: face.height; SaveBar { app: face.app; behind: face.behind } }
    ScrollBar { target: scroll; anchors.right: parent.right; anchors.rightMargin: 3; y: scroll.y; height: scroll.height }

    // 15 s to say that a change of the displays looks good
    Notice {
        id: notice
        visible: face.app.displayPending
        x: face.side; y: bar.height; width: face.width - x; height: visible ? 64 : 0
        icon: "desktop"; ink: Theme.red; strong: true
        text: qsTr("Do the displays look good? Reverting in %1 s.").arg(face.app.displaySeconds)
        action: qsTr("Keep"); onClicked: face.app.actions.act("confirmDisplay")
    }

    BarButton {
        visible: notice.visible
        anchors { right: parent.right; rightMargin: 180; verticalCenter: notice.verticalCenter }
        icon: "undo"; label: notice.width >= 620 ? qsTr("Revert") : ""; tip: qsTr("Revert"); onActivated: face.app.actions.act("revertDisplay")
    }

    Rail { visible: face.sided; app: face.app; y: bar.height; width: face.side; height: face.height - y }
    Rectangle { visible: !face.sided && face.app.drawerOpen; anchors.fill: parent; anchors.topMargin: bar.height; color: Qt.rgba(0, 0, 0, 0.5); MouseArea { anchors.fill: parent; onClicked: face.app.drawerOpen = false } }
    Rail { visible: !face.sided && face.app.drawerOpen; app: face.app; y: bar.height; width: Math.min(272, face.width); height: face.height - y }

    SearchBar { id: bar; app: face.app; drawer: !face.sided; width: parent.width }
    Found { app: face.app; visible: face.app.searchOpen; x: Math.max(0, Math.min(face.width - width, bar.fieldX)); y: bar.height; width: Math.min(440, face.width); most: face.height - y - 12 }
}
