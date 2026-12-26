import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import Nakar.Index

// The front page in angular themes: the banner of the computer, four measures that open their page, the state and the shortcuts.
Column {
    id: home
    property var app: null
    property bool slim: false
    property bool low: false
    readonly property var now: app?.be?.startup ?? ({})
    readonly property var pc: now.machine || ({})
    readonly property var battery: (now.power || {}).battery || ({})
    readonly property var disk: { const l = pc.disks || []; return l.find(d => d.mount === "/") || l[0] || null; }
    readonly property var alerts: now.alerts || []
    readonly property var network: now.network || ({})
    readonly property real gap: 12
    width: parent ? parent.width : 600
    spacing: width < 520 ? 14 : 20
    function gb(mb) { return Qt.locale().toString(mb / 1024, "f", mb < 10240 ? 1 : 0); }
    function short(name) { return String(name || "").replace(/^\d+(st|nd|rd|th) Gen /i, "").replace(/\((R|TM)\)/gi, "").replace(/\b(CPU|Processor|with .*)\b.*$/i, "").replace(/\s*@.*$/, "").replace(/\s+/g, " ").trim(); }
    // what each page has to say right now; without it, what it is for
    function live(id) {
        const bt = now.bluetooth || {}, son = now.sound || {}, light = now.brightness || {}, n = bt.connectedCount || 0;
        if (id === "network") return network.airplane ? qsTr("Airplane mode") : network.connected ? (network.name || qsTr("Connected", "device")) : qsTr("Not connected");
        if (id === "bluetooth" && bt.present !== undefined) return !bt.present ? qsTr("Unavailable") : !bt.powered ? qsTr("Disabled") : n === 0 ? qsTr("Enabled") : n === 1 ? qsTr("1 connected") : qsTr("%1 connected").arg(n);
        if (id === "sound" && (son.muted || son.volume !== undefined)) return son.muted ? qsTr("Muted") : [son.outputName || son.device || "", Math.round(son.volume * 100) + " %"].filter(x => x).join("  ·  ");
        if (id === "screens" && light.present) return qsTr("Brightness %1%").arg(Math.round(light.percent || 0));
        if (id === "appearance") return Theme.dark ? qsTr("Dark mode") : qsTr("Light mode");
        if (id === "power") return battery.present ? Math.round(battery.percent || 0) + " %" : qsTr("AC power");
        return Pages.byId(id).desc;
    }
    function since(s) { const d = Math.floor(s / 86400), h = Math.floor(s / 3600) % 24, m = Math.floor(s / 60) % 60; return d ? qsTr("%1 d %2 h").arg(d).arg(h) : h ? qsTr("%1 h %2 min").arg(h).arg(m) : qsTr("%1 min").arg(m); }

    component Label: Text { elide: Text.ElideRight; textFormat: Text.PlainText; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 1.4 }

    // ── the banner ──
    Item {
        id: hero
        readonly property bool small: home.low || width < 380
        readonly property int cut: small ? 10 : 16
        readonly property var face: Theme.crest.portrait || null
        property bool naming: false
        width: parent.width; height: small ? 88 : 156; clip: true
        Shape { anchors.fill: parent; ShapePath { strokeWidth: 1; strokeColor: Theme.lineA(0.16); fillColor: Theme.panel; PathSvg { path: "M0.5 0.5 H" + (hero.width - 0.5) + " V" + (hero.height - hero.cut - 0.5) + " L" + (hero.width - hero.cut - 0.5) + " " + (hero.height - 0.5) + " H0.5 Z" } } }
        Rectangle {
            x: 4; y: 1; width: hero.width * 0.6; height: hero.height - 2
            gradient: Gradient { orientation: Gradient.Horizontal; GradientStop { position: 0; color: Theme.fade(Theme.red, 0.14) } GradientStop { position: 0.65; color: Theme.fade(Theme.red, 0.02) } GradientStop { position: 1; color: Theme.fade(Theme.red, 0) } }
        }
        Rectangle { width: 4; height: parent.height; color: Theme.red }
        VIcon { visible: hero.width >= 420; anchors.right: card.visible ? card.left : parent.right; anchors.rightMargin: card.visible ? 22 : 28; anchors.verticalCenter: parent.verticalCenter; name: "mark"; size: hero.height * 0.78; opacity: 0.05 }
        Item {
            id: card
            visible: !!hero.face && art.status === Image.Ready && hero.width >= 500
            anchors { right: parent.right; rightMargin: hero.small ? 14 : 18; verticalCenter: parent.verticalCenter }
            height: hero.height - (hero.small ? 16 : 28); width: Math.round(height * 0.78); clip: true
            Image { id: art; readonly property var f: hero.face || ({ x: 0, y: 0, side: 1 }); source: hero.face ? hero.face.picture : ""; asynchronous: true; mipmap: true; width: parent.width / f.side; height: implicitWidth ? width * implicitHeight / implicitWidth : 0; x: -f.x * width; y: -f.y * width }
            Rectangle { anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.creamA(0.28) }
            Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 3; color: Theme.red }
        }
        Column {
            x: hero.small ? 16 : 24; anchors.verticalCenter: parent.verticalCenter; spacing: 2
            width: Math.max(40, hero.width - x - (card.visible ? card.width + 36 : 24))
            Label { visible: !hero.small; width: parent.width; text: "// " + qsTr("Active computer").toUpperCase(); color: Theme.red; font.pixelSize: 10; font.letterSpacing: 2.2 }
            Item {
                width: parent.width; height: name.height
                Text { id: name; visible: !hero.naming; width: Math.min(implicitWidth, parent.width - 40); elide: Text.ElideRight; text: (home.pc.hostname || "NakarOS").toUpperCase(); color: Theme.white; font.family: Theme.display; font.pixelSize: hero.small ? 32 : 52 }
                BarButton { visible: !hero.naming; x: name.width + 8; anchors.verticalCenter: parent.verticalCenter; icon: "pencil"; tip: qsTr("Rename"); onActivated: { edit.text = home.pc.hostname || ""; hero.naming = true; edit.focusAll(); } }
                TextField {
                    id: edit
                    visible: hero.naming; width: Math.min(320, parent.width); anchors.verticalCenter: parent.verticalCenter; hint: qsTr("Computer name")
                    onCancelled: { hero.naming = false; home.app.refocus(); }
                    onAccepted: { const h = text.trim(); if (h && h !== home.pc.hostname) home.app.applyChange("machine", "rename", { hostname: h }, null, qsTr("Computer name updated")); hero.naming = false; home.app.refocus(); }
                }
            }
            Text { width: parent.width; elide: Text.ElideRight; text: ["NakarOS", home.pc.os && home.pc.os !== "NakarOS" ? home.pc.os.replace(/^NakarOS\s*/, "") : "", "KWin (Wayland)"].filter(x => x).join("   ·   "); color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold; font.letterSpacing: 0.6 } // untranslated
            Label { visible: !hero.small; width: parent.width; topPadding: 4; text: [home.pc.uptime ? qsTr("On for %1").arg(home.since(home.pc.uptime)).toUpperCase() : "", home.pc.model || ""].filter(x => x).join("   ·   ") }
        }
    }

    // ── four measures ──
    component Measure: Item {
        id: box
        property string icon: ""
        property string label: ""
        property string value: ""
        property string sub: ""
        property real level: -1
        property color ink: level > 0.9 ? Theme.red : level > 0.75 ? Theme.mix(Theme.gold, Theme.red, 0.45) : Theme.teal
        property string page: ""
        readonly property bool lit: mouse.containsMouse || activeFocus
        width: tiles.one; height: 114; activeFocusOnTab: true
        Accessible.role: Accessible.Button; Accessible.name: label + ": " + value + ". " + sub
        Keys.onReturnPressed: home.app.go(page, "", true)
        Rectangle { anchors.fill: parent; color: box.lit ? Theme.tile : Theme.panel; border.width: 1; border.color: Theme.lineA(box.lit ? 0.16 : 0.09); Behavior on color { ColorAnimation { duration: 120 } } }
        Rectangle { x: parent.width - 10; width: 10; height: 2; color: Theme.red; opacity: box.lit ? 1 : 0.4 }
        Rectangle { x: parent.width - 2; width: 2; height: 10; color: Theme.red; opacity: box.lit ? 1 : 0.4 }
        Column {
            x: 16; y: 14; width: parent.width - 32; spacing: 5
            Row { width: parent.width; spacing: 8; VIcon { anchors.verticalCenter: parent.verticalCenter; name: box.icon || "mark"; size: 13; color: box.lit ? Theme.red : Theme.muted } Label { width: parent.width - 21; text: box.label.toUpperCase() } }
            Text { width: parent.width; elide: Text.ElideRight; text: box.value.toUpperCase(); color: Theme.white; font.family: Theme.display; font.pixelSize: 30; minimumPixelSize: 20; fontSizeMode: Text.HorizontalFit; height: 38; verticalAlignment: Text.AlignVCenter }
            Text { width: parent.width; elide: Text.ElideRight; text: box.sub.toUpperCase(); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Medium }
        }
        Rectangle { visible: box.level >= 0; x: 16; anchors.bottom: parent.bottom; anchors.bottomMargin: 12; width: parent.width - 32; height: 3; color: Theme.lineA(0.1); Rectangle { width: parent.width * Math.min(1, Math.max(0, box.level)); height: parent.height; color: box.ink } }
        MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: home.app.go(box.page, "", true) }
    }
    Grid {
        id: tiles
        columns: width >= 860 ? 4 : width >= 420 ? 2 : 1; spacing: home.gap; width: parent.width
        readonly property real one: (width - spacing * (columns - 1)) / columns
        Measure { page: "about"; icon: "speed"; label: qsTr("Processor"); value: home.short(home.pc.cpu) || "—"; sub: [home.pc.cores ? qsTr("%1 threads").arg(home.pc.cores) : "", home.pc.temperature ? home.pc.temperature + " °C" : ""].filter(x => x).join("  ·  "); level: home.pc.temperature ? home.pc.temperature / 100 : -1 }
        Measure { readonly property real used: home.pc.ramMb ? 1 - (home.pc.ramFreeMb || 0) / home.pc.ramMb : 0; page: "about"; icon: "grid"; label: qsTr("Memory"); value: home.pc.ramMb ? home.gb(home.pc.ramMb - (home.pc.ramFreeMb || 0)) + " / " + home.gb(home.pc.ramMb) + " GB" : "—"; sub: home.pc.ramMb ? qsTr("%1% in use").arg(Math.round(used * 100)) : ""; level: used }
        Measure { readonly property real used: home.disk && home.disk.total ? 1 - home.disk.free / home.disk.total : 0; page: "storage"; icon: "drive"; label: qsTr("Disk"); value: home.disk ? qsTr("%1 GB free").arg(home.gb(home.disk.free / 1048576)) : "—"; sub: home.disk ? qsTr("%1% in use").arg(Math.round(used * 100)) + "  ·  " + qsTr("of %1 GB").arg(home.gb(home.disk.total / 1048576)) : ""; level: used }
        Measure {
            readonly property bool own: !!home.battery.present
            page: own ? "power" : "screens"; icon: own ? "bolt" : "desktop"; label: own ? qsTr("Battery") : qsTr("Graphics"); ink: Theme.cream
            value: own ? Math.round(home.battery.percent || 0) + " %" : home.short(((home.pc.gpus || [])[0] || {}).name || (home.pc.gpus || [])[0] || "") || "—"
            sub: !own ? "" : home.battery.status === "Charging" ? qsTr("Charging") : home.battery.status === "Full" ? qsTr("Full") : home.battery.status === "Discharging" ? qsTr("On battery") : qsTr("Plugged in")
            level: own ? (home.battery.percent || 0) / 100 : -1
        }
    }

    // ── the panels: a title on its line and what goes under it ──
    component Panel: Item {
        id: panel
        default property alias content: body.data
        property string title: ""
        property string note: ""
        width: home.width; height: body.y + body.height + 16
        Rectangle { anchors.fill: parent; color: Theme.panel; border.width: 1; border.color: Theme.lineA(0.09) }
        Rectangle { x: 17; y: 22; width: 6; height: 6; rotation: 45; color: Theme.red }
        Text { id: head; x: 31; y: 16; text: panel.title.toUpperCase(); color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.Bold; font.letterSpacing: 1.6 }
        Rectangle { x: head.x + head.width + 12; y: 25; width: Math.max(0, parent.width - x - 16 - (more.visible ? more.width + 12 : 0)); height: 1; color: Theme.lineA(0.09) }
        Label { id: more; visible: panel.note !== "" && parent.width > head.width + implicitWidth + 90; anchors.right: parent.right; anchors.rightMargin: 16; y: 18; text: panel.note.toUpperCase(); font.letterSpacing: 1 }
        Column { id: body; x: 16; y: 46; width: parent.width - 32; spacing: 8 }
    }
    component Line: Item {
        id: line
        property string text: ""
        property string action: ""
        property color ink: Theme.teal
        signal act()
        width: parent ? parent.width : 0; height: Math.max(44, words.height + 20)
        Rectangle { anchors.fill: parent; color: Theme.mix(Theme.nav, Theme.panel, 0.35); border.width: 1; border.color: Theme.lineA(0.09) }
        Rectangle { x: 3; y: 1; width: Math.min(200, parent.width - 4); height: parent.height - 2; gradient: Gradient { orientation: Gradient.Horizontal; GradientStop { position: 0; color: Theme.fade(line.ink, 0.16) } GradientStop { position: 1; color: Theme.fade(line.ink, 0) } } }
        Rectangle { width: 3; height: parent.height; color: line.ink }
        Rectangle { x: 15; anchors.verticalCenter: parent.verticalCenter; width: 6; height: 6; rotation: 45; color: line.ink }
        Text { id: words; x: 30; width: parent.width - x - (go.visible ? go.width + 20 : 12); anchors.verticalCenter: parent.verticalCenter; wrapMode: Text.Wrap; text: line.text; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold }
        Rectangle {
            id: go
            visible: line.action !== ""; anchors.right: parent.right; anchors.rightMargin: 9; anchors.verticalCenter: parent.verticalCenter
            width: doing.implicitWidth + 24; height: 28; color: press.containsMouse ? Theme.cream : "transparent"; border.width: 1; border.color: Theme.creamA(0.45)
            Text { id: doing; anchors.centerIn: parent; text: line.action.toUpperCase(); color: press.containsMouse ? Theme.nav : Theme.cream; font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 1.2 }
            MouseArea { id: press; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: line.act() }
        }
    }
    Panel {
        visible: !!home.now.machine
        title: qsTr("Status"); note: home.alerts.length === 0 ? qsTr("Everything in order") : home.alerts.length === 1 ? qsTr("1 warning") : qsTr("%1 warnings").arg(home.alerts.length)
        Repeater { model: home.alerts; Line { required property var modelData; ink: modelData.level === "info" ? Theme.gold : Theme.mix(Theme.gold, Theme.red, 0.45); text: modelData.title + (modelData.detail ? ". " + modelData.detail : ""); action: modelData.actionLabel || qsTr("Open"); onAct: home.app.openTarget(modelData.target || "startup") } }
        Line { visible: !home.alerts.some(a => a.id === "system_update"); text: qsTr("The system is up to date."); action: qsTr("View", "versions"); onAct: home.app.go("system", "", true) }
        Line { ink: home.network.connected ? Theme.teal : Theme.gold; text: home.network.airplane ? qsTr("Airplane mode") : home.network.connected ? qsTr("Connected to %1").arg(home.network.name || qsTr("the network")) : qsTr("Not connected"); action: qsTr("Network"); onAct: home.app.go("network", "", true) }
    }
    Panel {
        id: quick
        readonly property var pinned: home.app ? home.app.pinnedPages || [] : []
        readonly property var ids: pinned.length ? pinned : ["sound", "network", "bluetooth", "screens", "appearance", "power"]
        title: qsTr("Quick access"); note: pinned.length ? qsTr("Pinned by you") : qsTr("Pin yours with ★")
        Grid {
            id: grid
            columns: quick.ids.length === 6 && width >= 660 ? 3 : Math.max(1, Math.min(quick.ids.length, Math.floor((width + 10) / 260))); spacing: 10; width: parent.width
            Repeater {
                model: quick.ids
                Item {
                    id: q
                    required property string modelData
                    readonly property var page: Pages.byId(modelData)
                    readonly property bool lit: mouse.containsMouse || activeFocus
                    width: (grid.width - grid.spacing * (grid.columns - 1)) / grid.columns; height: 56; activeFocusOnTab: true
                    Accessible.role: Accessible.Button; Accessible.name: page.title
                    Keys.onReturnPressed: home.app.go(modelData, "", true)
                    Rectangle { anchors.fill: parent; color: q.lit ? Theme.tile : Theme.mix(Theme.nav, Theme.panel, 0.35); border.width: 1; border.color: Theme.lineA(q.lit ? 0.16 : 0.09) }
                    Rectangle { x: 10; anchors.verticalCenter: parent.verticalCenter; width: 34; height: 34; color: q.lit ? Theme.fade(Theme.red, 0.14) : Theme.lineA(0.05); border.width: 1; border.color: q.lit ? Theme.red : Theme.lineA(0.09); VIcon { anchors.centerIn: parent; name: q.page.icon; size: 16; color: q.lit ? Theme.red : Theme.creamA(0.85) } }
                    Column {
                        x: 54; width: parent.width - 78; anchors.verticalCenter: parent.verticalCenter; spacing: 1
                        Text { width: parent.width; elide: Text.ElideRight; text: q.page.title.toUpperCase(); color: q.lit ? Theme.white : Theme.cream; font.family: Theme.ui; font.pixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 1 }
                        Text { width: parent.width; elide: Text.ElideRight; text: home.live(q.modelData); color: Theme.muted; font.family: Theme.ui; font.pixelSize: 11 }
                    }
                    Text { anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; text: "›"; color: q.lit ? Theme.red : Theme.muted; font.pixelSize: 18; font.weight: Font.Bold }
                    MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: home.app.go(q.modelData, "", true) }
                }
            }
        }
    }

    // ── the last things you changed: each opens where it is ──
    Panel {
        id: changed
        readonly property var recents: home.app ? home.app.recentChanges || [] : []
        visible: recents.length > 0
        title: qsTr("Recently changed")
        Column {
            width: parent.width; spacing: 4
            Repeater {
                model: changed.recents
                Item {
                    id: r
                    required property var modelData
                    readonly property bool lit: go.containsMouse || activeFocus
                    width: parent.width; height: 36; activeFocusOnTab: true
                    Accessible.role: Accessible.Button; Accessible.name: modelData.label || ""
                    Keys.onReturnPressed: home.app.go(modelData.page, modelData.anchor || "", true)
                    Rectangle { anchors.fill: parent; color: r.lit ? Theme.tile : Theme.mix(Theme.nav, Theme.panel, 0.35); border.width: 1; border.color: Theme.lineA(r.lit ? 0.16 : 0.09) }
                    VIcon { x: 12; anchors.verticalCenter: parent.verticalCenter; name: Pages.byId(r.modelData.page).icon; size: 14; color: r.lit ? Theme.red : Theme.creamA(0.8) }
                    Text { x: 38; width: parent.width - 66; anchors.verticalCenter: parent.verticalCenter; elide: Text.ElideRight; text: r.modelData.label || ""; color: r.lit ? Theme.white : Theme.cream; font.family: Theme.ui; font.pixelSize: 13; font.weight: Font.DemiBold }
                    Text { anchors.right: parent.right; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter; text: "›"; color: r.lit ? Theme.red : Theme.muted; font.pixelSize: 18; font.weight: Font.Bold }
                    MouseArea { id: go; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: home.app.go(r.modelData.page, r.modelData.anchor || "", true) }
                }
            }
        }
    }
}
