import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."
import Nakar.Index
import "../Menus.js" as Menus

// Official Nacre face for Settings.
// Uses only Theme.rim, Theme.under, Theme.gutter, TopBar, Slab, SectionHead, Columns, and Blank.
// Content reaches the bottom edge of the window when scrolling.
Item {
    id: face
    required property var app

    readonly property Item behind: shell.behind
    readonly property Item page: pageLoader.item
    readonly property bool slim: width < 620
    readonly property bool low: height < 380
    readonly property bool sided: width >= 820
    readonly property int sideW: 240
    readonly property int contentX: sided ? (Theme.rim + sideW + Theme.rim) : Theme.rim
    readonly property int contentW: Math.max(120, width - contentX - Theme.rim)
    readonly property real middleX: contentX + contentW / 2

    function toastY(h) { return height - h - Theme.rim - 8; }
    function focusSearch(t) {
        searchBox.start();
        if (t !== undefined && t !== null && t !== "") {
            searchBox.text = t;
            app.setSearch(t);
        }
    }
    function clearSearch() {
        if (searchBox.text !== "") searchBox.text = "";
    }

    // Flat sidebar list (Home + groups with their visible pages)
    readonly property var navItems: {
        var vis = app.visiblePages;
        var out = [{ kind: "page", page: Pages.byId("startup") }];
        var gList = Pages.groupList();
        for (var gi = 0; gi < gList.length; gi++) {
            var g = gList[gi];
            var kids = [];
            for (var pi = 0; pi < vis.length; pi++) {
                if (vis[pi].group === g.id) kids.push(vis[pi]);
            }
            if (kids.length > 0) {
                out.push({ kind: "group", label: g.label });
                for (var k = 0; k < kids.length; k++) out.push({ kind: "page", page: kids[k] });
            }
        }
        return out;
    }

    readonly property string activeGroup: Pages.groupForPage(app.pageId)

    Shell {
        id: shell

        // ---- Main content area: starts at Theme.under and reaches the bottom edge while scrolling ----
        Item {
            id: stage
            x: face.contentX
            y: Theme.under
            width: face.contentW
            height: Math.max(80, face.height - Theme.under)

            // 15 s confirmation banner for display changes
            Rectangle {
                id: displayBanner
                objectName: "wide"
                visible: face.app.displayPending
                width: parent.width
                height: visible ? Math.max(48, dbRow.implicitHeight + 16) : 0
                radius: Theme.r(20)
                color: Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.14)
                border.width: 1
                border.color: Theme.red
                z: 5

                Row {
                    id: dbRow
                    anchors.left: parent.left; anchors.right: parent.right
                    anchors.leftMargin: 16; anchors.rightMargin: 16
                    anchors.verticalCenter: parent.verticalCenter
                    spacing: 12

                    VIcon { anchors.verticalCenter: parent.verticalCenter; name: "desktop"; size: 18; color: Theme.accentText }
                    Say {
                        anchors.verticalCenter: parent.verticalCenter
                        width: Math.max(80, parent.width - 18 - 12 - dbBtns.width - 12)
                        wrapMode: Text.Wrap
                        maximumLineCount: 2
                        size: 13
                        strong: 600
                        text: qsTr("Do the displays look good? Reverting in %1 s.").arg(face.app.displaySeconds)
                    }
                    Row {
                        id: dbBtns
                        anchors.verticalCenter: parent.verticalCenter
                        spacing: 8
                        RoundButton { size: 32; filled: true; label: qsTr("Keep"); onClicked: face.app.actions.act("confirmDisplay") }
                        RoundButton { size: 32; soft: true; label: qsTr("Revert"); onClicked: face.app.actions.act("revertDisplay") }
                    }
                }
            }

            Flickable {
                id: scroll
                anchors.left: parent.left
                anchors.right: parent.right
                anchors.top: displayBanner.visible ? displayBanner.bottom : parent.top
                anchors.topMargin: displayBanner.visible ? 12 : 0
                anchors.bottom: parent.bottom
                bottomMargin: Theme.rim + (face.app.unsaved > 0 ? 48 + Theme.rim : 0)      // what is last can be seen above the bar
                clip: true
                contentWidth: width
                contentHeight: pageLoader.item ? pageLoader.item.implicitHeight : 0
                boundsBehavior: Flickable.StopAtBounds

                onWidthChanged: contentWidth = width

                Connections {
                    target: face.app
                    function onPageIdChanged() { scroll.contentY = 0; }
                    function onAnchorIdChanged() { if (face.app.pageId === "themes") scroll.contentY = 0; }
                }

                Loader {
                    id: pageLoader
                    width: scroll.width
                    source: {
                        if (face.activeGroup === "home") return "PageHome.qml";
                        if (face.activeGroup === "conn") return "PageConn.qml";
                        if (face.activeGroup === "media") return "PageMedia.qml";
                        if (face.activeGroup === "themes") return "PageThemes.qml";
                        if (face.activeGroup === "mascot") return "PageMascot.qml";
                        if (face.activeGroup === "look") return "PageLook.qml";
                        if (face.activeGroup === "input") return "PageInput.qml";
                        if (face.activeGroup === "appsPower") return "PageAppsPower.qml";
                        if (face.activeGroup === "system") return "PageSystem.qml";
                        return "";
                    }
                    onLoaded: {
                        if (item) {
                            item.app = face.app;
                            item.slim = Qt.binding(function() { return face.slim; });
                            item.low = Qt.binding(function() { return face.low; });
                        }
                    }
                }
            }

            ScrollBar {
                target: scroll
                x: stage.width + Math.max(1, Math.round((Theme.rim - width) / 2))
                anchors.top: scroll.top
                anchors.bottom: scroll.bottom
                anchors.bottomMargin: Theme.rim
            }
        }

        islands: [
            Item { x: face.contentX; width: face.contentW; height: face.height; z: 40; SaveBar { app: face.app; behind: shell.behind } },

            // ---- Shared top bar (TopBar already uses Theme.rim, Theme.under, and objectName: "edge") ----
            TopBar {
                id: top
                win: face.app
                behind: shell.behind
                showTitle: false
                lead: [
                    RoundButton {
                        visible: !face.sided
                        size: 36
                        icon: "grid"
                        on: face.app.drawerOpen
                        tip: qsTr("Sections")
                        onClicked: face.app.actions.act("drawer")
                    },
                    RoundButton {
                        size: 36
                        icon: "back"
                        enabled: face.app.canBack
                        tip: qsTr("Back (Alt+←)")
                        onClicked: face.app.actions.act("back")
                    },
                    RoundButton {
                        visible: !face.slim
                        size: 36
                        icon: "forward"
                        enabled: face.app.canForward
                        tip: qsTr("Forward (Alt+→)")
                        onClicked: face.app.actions.act("forward")
                    },
                    Item {
                        visible: face.width >= 380
                        width: Math.min(Math.ceil(titleTxt.implicitWidth) + 16, Math.max(64, top.rightStart - 120))
                        height: 36
                        Say {
                            id: titleTxt
                            x: 4
                            width: parent.width - 12
                            anchors.verticalCenter: parent.verticalCenter
                            title: true
                            size: 16
                            text: face.sided ? qsTr("Settings") : Pages.displayTitle(face.app.pageMeta, face.app.be.hw)
                        }
                    }
                ]
                tools: [
                    SearchPill {
                        id: searchBox
                        hint: qsTr("Search settings…")
                        wide: face.slim ? Math.max(120, Math.min(180, top.width - 150)) : Math.min(260, Math.max(180, top.width * 0.28))
                        onTextChanged: face.app.setSearch(text)
                        onAccepted: face.app.openSearchResult()
                        onDone: face.app.closeSearch()
                        Keys.onDownPressed: face.app.stepSearch(1)
                        Keys.onUpPressed: face.app.stepSearch(-1)
                    },
                    RoundButton {
                        visible: face.app.canUndo && !face.slim
                        size: 36
                        icon: "undo"
                        tip: qsTr("Undo (Ctrl+Z)")
                        onClicked: face.app.actions.act("undo")
                    },
                    RoundButton {
                        id: moreBtn
                        size: 36
                        icon: "more"
                        tip: qsTr("More options")
                        onClicked: face.app.openPick(moreBtn, Menus.pageMore(face.app), true)
                    }
                ]
            },

            // ---- Left side island (`objectName: "panel"` for the automatic rule) ----
            Item {
                id: sideIsland
                objectName: "panel"
                visible: face.sided
                x: Theme.rim
                y: Theme.under
                width: face.sideW
                height: Math.max(80, face.height - Theme.under - Theme.rim)
                z: 20

                Glass { anchors.fill: parent; radius: Theme.r(26); behind: shell.behind }

                ListView {
                    id: sideList
                    anchors.fill: parent
                    anchors.margins: 8
                    clip: true
                    spacing: 2
                    boundsBehavior: Flickable.StopAtBounds
                    model: face.navItems

                    function ensureActiveVisible() {
                        var arr = face.navItems || [];
                        for (var i = 0; i < arr.length; i++) {
                            if (arr[i].kind === "page" && arr[i].page.id === face.app.pageId) {
                                sideList.positionViewAtIndex(i, ListView.Contain);
                                break;
                            }
                        }
                    }

                    Connections {
                        target: face.app
                        function onPageIdChanged() { Qt.callLater(sideList.ensureActiveVisible); }
                    }
                    Component.onCompleted: Qt.callLater(ensureActiveVisible)

                    delegate: Item {
                        required property var modelData
                        readonly property bool isGroup: modelData.kind === "group"
                        readonly property bool active: !isGroup && modelData.page.id === face.app.pageId
                        width: sideList.width
                        height: isGroup ? 28 : 36

                        Say {
                            visible: isGroup
                            x: 12
                            anchors.bottom: parent.bottom
                            anchors.bottomMargin: 4
                            width: parent.width - 24
                            quiet: true
                            size: 11
                            strong: 650
                            text: isGroup ? modelData.label : ""
                        }

                        Rectangle {
                            visible: !isGroup
                            anchors.fill: parent
                            radius: Theme.r(12)
                            color: active
                                ? Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.16)
                                : (navMa.containsMouse ? Theme.creamA(0.06) : "transparent")
                            Behavior on color { ColorAnimation { duration: 120 } }
                        }

                        Row {
                            visible: !isGroup
                            anchors.left: parent.left; anchors.right: parent.right
                            anchors.leftMargin: 12; anchors.rightMargin: 12
                            anchors.verticalCenter: parent.verticalCenter
                            spacing: 12

                            VIcon {
                                anchors.verticalCenter: parent.verticalCenter
                                name: !isGroup ? modelData.page.icon : "home"
                                size: 17
                                color: active ? Theme.accentText : Theme.muted
                            }
                            Say {
                                anchors.verticalCenter: parent.verticalCenter
                                width: parent.width - 29 - (dot.visible ? 18 : 0)
                                size: 13
                                strong: active ? 660 : 520
                                color: active ? Theme.accentText : Theme.cream
                                text: !isGroup ? Pages.displayTitle(modelData.page, face.app.be.hw) : ""
                            }
                        }
                        Rectangle {        // something there is not saved
                            id: dot
                            visible: !isGroup && face.app.be.pendingOn(modelData.page.id) > 0
                            anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                            width: 6; height: 6; radius: 3; color: Theme.red
                        }

                        MouseArea {
                            id: navMa
                            anchors.fill: parent
                            enabled: !isGroup
                            hoverEnabled: true
                            cursorShape: Qt.PointingHandCursor
                            onClicked: face.app.go(modelData.page.id, "", true)
                        }
                    }
                }
            },

            // ---- Slide-out sidebar drawer in narrow windows ----
            Item {
                id: drawerOverlay
                visible: !face.sided && face.app.drawerOpen
                anchors.fill: parent
                z: 45

                Rectangle {
                    anchors.fill: parent
                    color: Qt.rgba(0, 0, 0, 0.36)
                    MouseArea { anchors.fill: parent; onClicked: face.app.drawerOpen = false }
                }

                Item {
                    x: Theme.rim
                    y: Theme.under
                    width: Math.min(260, face.width - 2 * Theme.rim)
                    height: Math.max(80, face.height - Theme.under - Theme.rim)
                    Glass { anchors.fill: parent; radius: Theme.r(26); tint: Theme.dark ? 0.88 : 0.90; behind: shell.behind }
                    ListView {
                        anchors.fill: parent
                        anchors.margins: 8
                        clip: true
                        spacing: 2
                        model: face.navItems
                        delegate: Item {
                            required property var modelData
                            readonly property bool isGroup: modelData.kind === "group"
                            readonly property bool active: !isGroup && modelData.page.id === face.app.pageId
                            width: ListView.view.width
                            height: isGroup ? 28 : 36
                            Say {
                                visible: isGroup
                                x: 12; anchors.bottom: parent.bottom; anchors.bottomMargin: 4
                                width: parent.width - 24; quiet: true; size: 11; strong: 650
                                text: isGroup ? modelData.label : ""
                            }
                            Rectangle {
                                visible: !isGroup
                                anchors.fill: parent; radius: Theme.r(12)
                                color: active ? Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.16) : (dMa.containsMouse ? Theme.creamA(0.06) : "transparent")
                            }
                            Row {
                                visible: !isGroup
                                anchors.left: parent.left; anchors.right: parent.right
                                anchors.leftMargin: 12; anchors.rightMargin: 12
                                anchors.verticalCenter: parent.verticalCenter
                                spacing: 12
                                VIcon { anchors.verticalCenter: parent.verticalCenter; name: !isGroup ? modelData.page.icon : "home"; size: 17; color: active ? Theme.accentText : Theme.muted }
                                Say { anchors.verticalCenter: parent.verticalCenter; width: parent.width - 29; size: 13; strong: active ? 660 : 520; color: active ? Theme.accentText : Theme.cream; text: !isGroup ? Pages.displayTitle(modelData.page, face.app.be.hw) : "" }
                            }
                            MouseArea {
                                id: dMa; anchors.fill: parent; enabled: !isGroup; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                                onClicked: face.app.go(modelData.page.id, "", true)
                            }
                        }
                    }
                }
            },

            // ---- Natural-language search dropdown ----
            Item {
                id: searchPopup
                visible: face.app.searchOpen
                x: Math.max(Theme.rim, Math.min(face.width - width - Theme.rim, face.contentX + face.contentW - width))
                y: Theme.under
                width: Math.min(440, face.width - 2 * Theme.rim)
                height: Math.min(Math.max(64, srCol.implicitHeight + 16), Math.max(80, face.height - Theme.under - Theme.rim))
                z: 55

                Glass { anchors.fill: parent; radius: Theme.r(20); tint: Theme.dark ? 0.90 : 0.94; behind: shell.behind }

                Flickable {
                    anchors.fill: parent
                    anchors.margins: 8
                    clip: true
                    contentWidth: width
                    contentHeight: srCol.implicitHeight
                    boundsBehavior: Flickable.StopAtBounds

                    Column {
                        id: srCol
                        width: parent.width
                        spacing: 4

                        Repeater {
                            model: face.app.searchResults
                            delegate: Item {
                                required property var modelData
                                required property int index
                                readonly property bool sel: index === face.app.searchIndex
                                width: srCol.width
                                height: 52

                                Rectangle {
                                    anchors.fill: parent
                                    radius: Theme.r(12)
                                    color: sel ? Theme.fade(Theme.red, Theme.dark ? 0.24 : 0.16) : (srMa.containsMouse ? Theme.creamA(0.06) : "transparent")
                                }

                                Row {
                                    anchors.left: parent.left; anchors.right: parent.right
                                    anchors.leftMargin: 12; anchors.rightMargin: 12
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: 12

                                    VIcon {
                                        anchors.verticalCenter: parent.verticalCenter
                                        name: Pages.byId(modelData.page).icon
                                        size: 18
                                        color: sel ? Theme.accentText : Theme.muted
                                    }
                                    Column {
                                        anchors.verticalCenter: parent.verticalCenter
                                        width: parent.width - 30
                                        spacing: 2
                                        Say { width: parent.width; size: 13; strong: 620; color: sel ? Theme.accentText : Theme.cream; text: modelData.title }
                                        Say { width: parent.width; quiet: true; size: 12; text: modelData.desc }
                                    }
                                }

                                MouseArea {
                                    id: srMa
                                    anchors.fill: parent
                                    hoverEnabled: true
                                    cursorShape: Qt.PointingHandCursor
                                    onClicked: face.app.openSearchResult(index)
                                }
                            }
                        }

                        Say {
                            visible: face.app.searchResults.length === 0
                            width: parent.width
                            padding: 12
                            quiet: true
                            size: 13
                            text: qsTr("No results for “%1”").arg(face.app.searchText)
                        }
                    }
                }
            }
        ]
    }
}
