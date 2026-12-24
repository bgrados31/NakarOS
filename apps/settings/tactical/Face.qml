import QtQuick
import Nakar.Parts
import ".."
import Nakar.Index
import "../Menus.js" as Menus

// Angular/tactical face of Settings (for the Valorant theme and angular themes).
// Shares 100% of the engine (shell.qml, Backend, Actions, Pages, Search, KeyMap).
// Sharp blocks, 3 px red bars, uppercase titles with Theme.display, colors always from Theme.
Item {
    id: face
    required property var app

    readonly property Item behind: face
    readonly property bool slim: width < 620
    readonly property bool sided: width >= 820
    readonly property int rim: slim ? 10 : 16
    readonly property int sideW: 236
    readonly property int topH: 52
    readonly property int contentX: sided ? (rim + sideW + rim) : rim
    readonly property int contentW: Math.max(120, width - contentX - rim)
    readonly property bool split: contentW >= 820
    readonly property int colW: split ? Math.floor((contentW - 16) / 2) : contentW
    readonly property real middleX: contentX + contentW / 2

    function toastY(h) { return height - h - rim - 8; }
    function focusSearch(t) {
        searchField.input.forceActiveFocus();
        if (t !== undefined && t !== null && t !== "") {
            searchField.text = t;
            app.setSearch(t);
        }
    }
    function clearSearch() {
        if (searchField.text !== "") searchField.text = "";
    }

    readonly property var navItems: {
        var vis = app.visiblePages;
        var out = [{ kind: "page", page: Pages.byId("startup") }];
        var gList = Pages.groups;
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

    // Angular tactical background
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0; color: Theme.pageTop }
            GradientStop { position: 1; color: Theme.pageLow }
        }
    }

    // Angular top bar (shared Header)
    Header {
        id: hdr
        width: parent.width
        title: qsTr("SETTINGS")
        back: face.app.canBack
        canFull: false
        trail: Pages.displayTitle(face.app.pageMeta, face.app.be.hw).toUpperCase()
        onBackClicked: face.app.actions.act("back")
        onCloseClicked: face.app.quit()
    }

    // Tactical toolbar (narrow menu, search, back/forward, reset)
    Item {
        id: toolRow
        x: face.rim; y: face.topH + 8
        width: face.width - 2 * face.rim
        height: 36

        Row {
            anchors.left: parent.left; anchors.verticalCenter: parent.verticalCenter; spacing: 8
            TextButton { visible: !face.sided; text: qsTr("SECTIONS"); onClicked: face.app.actions.act("drawer") }
            TextButton { visible: !face.slim; text: qsTr("BACK"); enabled: face.app.canBack; onClicked: face.app.actions.act("back") }
            TextButton { visible: !face.slim; text: qsTr("FORWARD"); enabled: face.app.canForward; onClicked: face.app.actions.act("forward") }
        }

        Row {
            anchors.right: parent.right; anchors.verticalCenter: parent.verticalCenter; spacing: 8
            TextField {
                id: searchField
                width: face.slim ? Math.max(120, toolRow.width - 120) : Math.min(280, toolRow.width * 0.35)
                hint: qsTr("Search settings…")
                icon: "search"
                onTextChanged: face.app.setSearch(text)
                onAccepted: face.app.openSearchResult()
            }
            TextButton {
                visible: face.app.pageMeta && face.app.pageMeta.resettable && face.app.be.modifiedList(face.app.pageId).length > 0 && !face.slim
                text: qsTr("RESTORE")
                onClicked: face.app.actions.act("resetPage")
            }
        }
    }

    // Tactical side rail
    Rectangle {
        id: rail
        visible: face.sided
        x: face.rim; y: face.topH + 56
        width: face.sideW
        height: Math.max(80, face.height - y - face.rim)
        color: Theme.panel
        border.width: 1; border.color: Theme.creamA(0.14)

        Rectangle { width: parent.width; height: 3; color: Theme.red }

        ListView {
            id: railList
            anchors.fill: parent; anchors.topMargin: 8; anchors.bottomMargin: 8
            clip: true; spacing: 2
            model: face.navItems
            delegate: Item {
                required property var modelData
                readonly property bool isGroup: modelData.kind === "group"
                readonly property bool active: !isGroup && modelData.page.id === face.app.pageId
                width: railList.width
                height: isGroup ? 26 : 34

                Text {
                    visible: isGroup
                    x: 12; anchors.bottom: parent.bottom; anchors.bottomMargin: 3
                    text: isGroup ? modelData.label.toUpperCase() : ""
                    color: Theme.muted; font.family: Theme.ui; font.pixelSize: 10; font.letterSpacing: 1; font.weight: Font.Bold
                }
                Rectangle {
                    visible: !isGroup
                    anchors.fill: parent
                    color: active ? Theme.fade(Theme.red, 0.2) : (rMa.containsMouse ? Theme.creamA(0.05) : "transparent")
                }
                Rectangle { visible: active; width: 3; height: parent.height; color: Theme.red }
                Row {
                    visible: !isGroup
                    anchors.left: parent.left; anchors.right: parent.right; anchors.leftMargin: 14; anchors.rightMargin: 10
                    anchors.verticalCenter: parent.verticalCenter; spacing: 10
                    VIcon { anchors.verticalCenter: parent.verticalCenter; name: !isGroup ? modelData.page.icon : "home"; size: 15; color: active ? Theme.red : Theme.muted }
                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        width: parent.width - 25; elide: Text.ElideRight
                        text: !isGroup ? Pages.displayTitle(modelData.page, face.app.be.hw).toUpperCase() : ""
                        color: active ? Theme.white : Theme.cream
                        font.family: Theme.ui; font.pixelSize: 12; font.weight: active ? Font.Bold : Font.Medium
                    }
                }
                MouseArea {
                    id: rMa; anchors.fill: parent; enabled: !isGroup; hoverEnabled: true; cursorShape: Qt.PointingHandCursor
                    onClicked: face.app.go(modelData.page.id, "", true)
                }
            }
        }
    }

    // Angular content area
    Flickable {
        id: scroll
        x: face.contentX; y: face.topH + 56
        width: face.contentW
        height: Math.max(80, face.height - y)
        bottomMargin: face.rim
        clip: true
        contentWidth: width
        contentHeight: bodyCol.implicitHeight
        boundsBehavior: Flickable.StopAtBounds

        Connections {
            target: face.app
            function onPageIdChanged() { scroll.contentY = 0; }
        }

        Column {
            id: bodyCol
            width: scroll.width
            spacing: 16

            // 15 s display banner
            Rectangle {
                visible: face.app.displayPending
                width: parent.width; height: 48
                color: Theme.fade(Theme.red, 0.2); border.width: 1; border.color: Theme.red
                Row {
                    anchors.fill: parent; anchors.leftMargin: 14; anchors.rightMargin: 14; spacing: 12
                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        width: Math.max(80, parent.width - 210); elide: Text.ElideRight
                        text: qsTr("DO THE DISPLAYS LOOK GOOD? REVERTING IN %1 S").arg(face.app.displaySeconds)
                        color: Theme.white; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold
                    }
                    MainButton { anchors.verticalCenter: parent.verticalCenter; text: qsTr("KEEP"); onClicked: face.app.actions.act("confirmDisplay") }
                    TextButton { anchors.verticalCenter: parent.verticalCenter; text: qsTr("REVERT"); onClicked: face.app.actions.act("revertDisplay") }
                }
            }

            // ---- TACTICAL HOME ----
            Column {
                id: homeCol
                visible: face.app.pageId === "startup"
                width: parent.width; spacing: 16
                readonly property var sum: face.app.be.startup || ({})
                readonly property var eq: sum.machine || ({})

                TBlock {
                    width: parent.width
                    accentTop: true
                    title: homeCol.eq.hostname || qsTr("SYSTEM SETTINGS")
                    badge: homeCol.eq.os || "NAKAROS"
                    Text {
                        width: parent.width; wrapMode: Text.Wrap
                        text: [homeCol.eq.cpu || "", homeCol.eq.ramMb ? qsTr("%1 GB RAM").arg(Math.round(homeCol.eq.ramMb / 1024)) : ""].filter(function(x) { return x !== ""; }).join("  ·  ") || qsTr("General device status and quick shortcuts.")
                        color: Theme.muted; font.family: Theme.ui; font.pixelSize: 13
                    }
                }

                Flow {
                    width: parent.width; spacing: 12
                    Repeater {
                        model: [
                            { page: "network", title: qsTr("NETWORK"), val: parent.parent.sum.network && parent.parent.sum.network.connected ? (parent.parent.sum.network.ssid || qsTr("Connected", "device")) : qsTr("Not connected") },
                            { page: "screens", title: qsTr("DISPLAYS"), val: qsTr("Displays & brightness") },
                            { page: "sound", title: qsTr("SOUND"), val: parent.parent.sum.sound && parent.parent.sum.sound.muted ? qsTr("Muted") : qsTr("Audio") },
                            { page: "appearance", title: qsTr("APPEARANCE"), val: qsTr("Themes & wallpaper") }
                        ]
                        delegate: TBlock {
                            required property var modelData
                            width: face.split ? Math.floor((scroll.width - 36) / 4) : (face.width >= 420 ? Math.floor((scroll.width - 12) / 2) : scroll.width)
                            title: modelData.title
                            Text { width: parent.width; elide: Text.ElideRight; text: modelData.val; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12 }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: face.app.go(modelData.page, "", true) }
                        }
                    }
                }

                Repeater {
                    model: parent.sum.alerts || []
                    delegate: TBlock {
                        required property var modelData
                        width: parent.width
                        accentTop: true
                        title: modelData.title || qsTr("NOTICE")
                        Text { width: parent.width; wrapMode: Text.Wrap; text: modelData.detail || ""; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12 }
                        TextButton { text: (modelData.actionLabel || qsTr("OPEN")).toUpperCase(); onClicked: face.app.openTarget(modelData.target || "startup") }
                    }
                }
            }

            // ---- DISPLAYS WITH MONITOR CANVAS ----
            Column {
                visible: face.app.pageId === "screens"
                width: parent.width; spacing: 16
                TBlock {
                    width: parent.width; accentTop: true; title: qsTr("MONITORS")
                    MonitorCanvas {
                        width: parent.width; height: 190
                        outputs: face.app.be.screens ? (face.app.be.screens.outputs || []) : []
                    }
                }
            }

            // ---- REMAINING PAGES (1–20): TACTICAL BLOCKS WITH REAL CONTROLS ----
            Column {
                visible: face.app.pageId !== "startup"
                width: parent.width; spacing: 16

                TBlock {
                    width: parent.width
                    accentTop: face.app.pageId !== "screens"
                    title: Pages.displayTitle(face.app.pageMeta, face.app.be.hw)
                    badge: face.app.be.modifiedList(face.app.pageId).length > 0 ? qsTr("%1 CHANGES").arg(face.app.be.modifiedList(face.app.pageId).length) : ""
                    Text {
                        width: parent.width; wrapMode: Text.Wrap
                        text: face.app.pageMeta ? face.app.pageMeta.desc : ""
                        color: Theme.muted; font.family: Theme.ui; font.pixelSize: 13
                    }

                    // Key direct controls per page
                    Check {
                        visible: face.app.pageId === "network"
                        text: qsTr("AIRPLANE MODE")
                        checked: !!(face.app.be.network && face.app.be.network.airplane)
                        onToggled: face.app.applyChange("network", "airplane", { enabled: !(face.app.be.network && face.app.be.network.airplane) }, null, qsTr("Airplane mode updated"))
                    }
                    Check {
                        visible: face.app.pageId === "screens"
                        text: qsTr("NIGHT LIGHT")
                        checked: !!(face.app.be.screens && face.app.be.screens.nightlight && face.app.be.screens.nightlight.on)
                        onToggled: face.app.applyChange("screens", "lighting", { on: !(face.app.be.screens && face.app.be.screens.nightlight && face.app.be.screens.nightlight.on) }, null, qsTr("Night light updated"))
                    }
                    Check {
                        visible: face.app.pageId === "sound"
                        text: qsTr("BOOST VOLUME ABOVE 100%")
                        checked: !!(face.app.be.sound && face.app.be.sound.overAmplify)
                        onToggled: face.app.applyChange("sound", "options", { overAmplify: !(face.app.be.sound && face.app.be.sound.overAmplify) }, null, qsTr("Volume boost updated"))
                    }
                    Check {
                        visible: face.app.pageId === "appearance"
                        text: qsTr("TRANSPARENCY & GLASS EFFECT")
                        checked: !(face.app.be.appearance && face.app.be.appearance.transparency === false)
                        onToggled: face.app.applyChange("appearance", "apply", { transparency: face.app.be.appearance && face.app.be.appearance.transparency === false }, null, qsTr("Transparency updated"))
                    }
                    Check {
                        visible: face.app.pageId === "desktop"
                        text: qsTr("AUTO-HIDE TOP BAR")
                        checked: !!(face.app.be.desktop && face.app.be.desktop.bar && face.app.be.desktop.bar.autoHide)
                        onToggled: face.app.applyChange("desktop", "apply", { bar: { autoHide: !(face.app.be.desktop && face.app.be.desktop.bar && face.app.be.desktop.bar.autoHide) } }, null, qsTr("Top bar auto-hide updated"))
                    }
                    Check {
                        visible: face.app.pageId === "windows"
                        text: qsTr("TILE WHEN DRAGGING TO EDGES")
                        checked: !(face.app.be.windows && face.app.be.windows.tiling && face.app.be.windows.tiling.enabled === false)
                        onToggled: face.app.applyChange("windows", "apply", { tiling: { enabled: face.app.be.windows && face.app.be.windows.tiling && face.app.be.windows.tiling.enabled === false } }, null, qsTr("Tiling updated"))
                    }
                    Check {
                        visible: face.app.pageId === "notifications"
                        text: qsTr("DO NOT DISTURB")
                        checked: !!(face.app.be.notifications && face.app.be.notifications.dnd)
                        onToggled: face.app.applyChange("notifications", "apply", { dnd: !(face.app.be.notifications && face.app.be.notifications.dnd) }, null, qsTr("Do not disturb updated"))
                    }
                    Check {
                        visible: face.app.pageId === "input"
                        text: qsTr("FLAT MOUSE ACCELERATION (PRECISE FOR GAMING)")
                        checked: !!(face.app.be.input && face.app.be.input.mouse && face.app.be.input.mouse.flat)
                        onToggled: face.app.applyChange("input", "apply", { mouse: { flat: !(face.app.be.input && face.app.be.input.mouse && face.app.be.input.mouse.flat) } }, null, qsTr("Mouse acceleration updated"))
                    }
                    Check {
                        visible: face.app.pageId === "privacy"
                        text: qsTr("REMEMBER RECENT FILES")
                        checked: !(face.app.be.privacy && face.app.be.privacy.recentFilesEnabled === false)
                        onToggled: face.app.applyChange("privacy", "apply", { recentFilesEnabled: face.app.be.privacy && face.app.be.privacy.recentFilesEnabled === false }, null, qsTr("Recent files updated"))
                    }
                    Check {
                        visible: face.app.pageId === "accessibility"
                        text: qsTr("REDUCE MOTION")
                        checked: !!(face.app.be.accessibility && face.app.be.accessibility.reduceMotion)
                        onToggled: face.app.applyChange("accessibility", "apply", { reduceMotion: !(face.app.be.accessibility && face.app.be.accessibility.reduceMotion) }, null, qsTr("Motion setting updated"))
                    }
                    Row {
                        visible: face.app.pageId === "about"
                        spacing: 10
                        MainButton { text: qsTr("COPY REPORT WITHOUT PERSONAL DATA"); onClicked: face.app.actions.act("copyReport") }
                    }
                }
            }
        }
    }

    // Side drawer in narrow windows
    Item {
        visible: !face.sided && face.app.drawerOpen
        anchors.fill: parent; z: 50
        Rectangle { anchors.fill: parent; color: Qt.rgba(0, 0, 0, 0.55); MouseArea { anchors.fill: parent; onClicked: face.app.drawerOpen = false } }
        Rectangle {
            x: face.rim; y: face.topH + 56
            width: Math.min(250, face.width - 2 * face.rim); height: face.height - y - face.rim
            color: Theme.panel; border.width: 1; border.color: Theme.red
            ListView {
                anchors.fill: parent; anchors.margins: 6; clip: true; spacing: 2
                model: face.navItems
                delegate: Item {
                    required property var modelData
                    readonly property bool isGroup: modelData.kind === "group"
                    width: ListView.view.width; height: isGroup ? 24 : 34
                    Text { visible: isGroup; x: 8; anchors.bottom: parent.bottom; text: isGroup ? modelData.label.toUpperCase() : ""; color: Theme.muted; font.pixelSize: 10; font.weight: Font.Bold }
                    Text { visible: !isGroup; x: 10; anchors.verticalCenter: parent.verticalCenter; text: !isGroup ? Pages.displayTitle(modelData.page, face.app.be.hw).toUpperCase() : ""; color: Theme.cream; font.pixelSize: 12 }
                    MouseArea { anchors.fill: parent; enabled: !isGroup; cursorShape: Qt.PointingHandCursor; onClicked: face.app.go(modelData.page.id, "", true) }
                }
            }
        }
    }

    // Tactical search dropdown
    Rectangle {
        visible: face.app.searchOpen
        x: Math.max(face.rim, face.width - width - face.rim)
        y: face.topH + 48
        width: Math.min(420, face.width - 2 * face.rim)
        height: Math.min(Math.max(56, tSrCol.implicitHeight + 16), Math.max(80, face.height - y - face.rim))
        color: Theme.panel; border.width: 1; border.color: Theme.red
        z: 60

        Flickable {
            anchors.fill: parent; anchors.margins: 8; clip: true
            contentWidth: width; contentHeight: tSrCol.implicitHeight
            Column {
                id: tSrCol; width: parent.width; spacing: 4
                Repeater {
                    model: face.app.searchResults
                    delegate: Item {
                        required property var modelData
                        required property int index
                        readonly property bool sel: index === face.app.searchIndex
                        width: tSrCol.width; height: 46
                        Rectangle { anchors.fill: parent; color: sel ? Theme.fade(Theme.red, 0.22) : (tsMa.containsMouse ? Theme.creamA(0.06) : "transparent") }
                        Column {
                            x: 10; width: parent.width - 20; anchors.verticalCenter: parent.verticalCenter; spacing: 2
                            Text { width: parent.width; elide: Text.ElideRight; text: modelData.title.toUpperCase(); color: sel ? Theme.white : Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold }
                            Text { width: parent.width; elide: Text.ElideRight; text: modelData.desc; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11 }
                        }
                        MouseArea { id: tsMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.openSearchResult(index) }
                    }
                }
            }
        }
    }
}
