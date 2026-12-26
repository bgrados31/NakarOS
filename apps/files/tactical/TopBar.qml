import QtQuick
import QtQuick.Shapes
import Nakar.Parts
import Nakar.Files
import "../Menus.js" as Menus

// The top bar, "where to go": the red plate (it goes home), a tab per place, the bookmarks and the free space.
// When it narrows, first the free space goes, then the plate keeps only the emblem, the tabs get narrower, the ones that don't fit
// go to a "»" menu (never the one in use), and at the end the plate. Close is the last to go.
Rectangle {
    id: bar
    required property var app
    property bool rail: false                    // the drives are in sight, on the right
    property string title: ""
    readonly property bool roomy: width >= 1180
    readonly property var disk: app.drives.current
    height: 54
    color: Theme.nav
    Rectangle { anchors.bottom: parent.bottom; width: parent.width; height: 1; color: Theme.creamA(0.06) }

    Item {
        id: brand
        visible: bar.width >= 260
        width: !visible ? 0 : bar.roomy ? Math.max(290, name.implicitWidth + 112) : 86; height: parent.height
        Behavior on width { NumberAnimation { duration: 160; easing.type: Easing.OutCubic } }
        Shape {
            anchors.fill: parent; preferredRendererType: Shape.CurveRenderer
            ShapePath { strokeWidth: -1; fillColor: brandMouse.containsMouse ? Theme.mix(Theme.red, Theme.white, 0.1) : Theme.red; PathSvg { path: "M0 0 H" + brand.width + " L" + (brand.width - 26) + " 54 H0 Z" } }
        }
        Row {
            x: 22; anchors.verticalCenter: parent.verticalCenter; spacing: 12
            VIcon { anchors.verticalCenter: parent.verticalCenter; name: "mark"; size: 28; color: Theme.nav }
            Text { id: name; visible: bar.roomy; anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: 2; text: bar.title; color: Theme.cream; font.family: Theme.display; font.pixelSize: 40 }
        }
        MouseArea { id: brandMouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: bar.app.navigate(bar.app.homeDir) }
    }
    WindowButtons { id: shut; win: bar.app; room: bar.width; anchors.right: parent.right; anchors.rightMargin: bar.width < 200 ? 2 : 10; anchors.verticalCenter: parent.verticalCenter; onCloseClicked: Qt.quit() }
    Row {
        id: money
        visible: bar.width >= 760 && !!bar.disk
        anchors.right: shut.left; anchors.rightMargin: 16; anchors.verticalCenter: parent.verticalCenter; spacing: 7
        VIcon { anchors.verticalCenter: parent.verticalCenter; name: "coin"; size: 17; color: Theme.cream; opacity: 0.85 }
        Text { anchors.verticalCenter: parent.verticalCenter; text: bar.disk ? Format.human(bar.disk.free) : ""; color: Theme.cream; font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 16; font.letterSpacing: 0.5 }
        Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("free", "disk space").toUpperCase(); color: Theme.muted; font.family: Theme.cond; font.pixelSize: 12; font.letterSpacing: 1 }
    }

    Item {
        id: area
        anchors.left: brand.right; anchors.leftMargin: bar.roomy ? 22 : 10; anchors.right: money.visible ? money.left : shut.left; anchors.rightMargin: 12
        height: parent.height; clip: true
        readonly property var all: bar.app.places.list.concat([{ label: bar.app.places.label(bar.app.trashDir), path: bar.app.trashDir, icon: "trash" }])
        readonly property bool loose: !bar.rail && bar.app.drives.list.length > 0      // the drives have nowhere else to be
        readonly property real room: width - (loose ? 40 : 0) - 44
        readonly property real gap: (room - (all.length - 1) * 6) / all.length > 60 ? 6 : 2
        readonly property int fit: Math.max(0, Math.floor((room + gap) / (38 + gap)))
        readonly property bool over: fit < all.length || loose
        readonly property var shown: {
            const n = fit >= all.length ? all.length : Math.max(0, loose ? fit : fit - 1), out = all.slice(0, n), here = all.findIndex(p => p.path === bar.app.dir);
            if (n && here >= n) out[n - 1] = all[here];
            return out;
        }
        readonly property real tabW: fit < all.length ? 38 : Math.max(38, Math.min(84, (room - (all.length - 1) * gap) / all.length))
        Row {
            height: parent.height; spacing: area.gap
            Repeater {
                model: area.shown
                PlaceTab { required property var modelData; app: bar.app; width: area.tabW; icon: modelData.icon; tip: modelData.label; path: modelData.path; on: bar.app.dir === path; onClicked: bar.app.navigate(path) }
            }
            PlaceTab { id: rest; visible: area.over; app: bar.app; text: "»"; tip: qsTr("More places"); onClicked: bar.app.menu.openFrom(rest, bar.others()) }
            Item { visible: area.width >= 90; width: 1; height: parent.height; Rectangle { anchors.centerIn: parent; width: 1; height: 22; color: Theme.creamA(0.15) } }
            PlaceTab {
                id: fav
                app: bar.app; icon: "star"; tip: qsTr("Bookmarks") + "  ·  Ctrl+B"; on: bar.app.places.isFav(bar.app.dir)
                onClicked: bar.app.menu.openFrom(fav, bar.bookmarks())
                // a folder dropped here becomes a bookmark
                DropArea { anchors.fill: parent; onEntered: d => d.accepted = d.hasUrls && d.urls.length === 1; onDropped: ev => { bar.app.actions.act("fav:" + Format.fromUrl(ev.urls[0])); ev.accept(Qt.LinkAction); } }
            }
        }
    }
    function bookmarks() {
        const a = bar.app, list = a.places.favorites.map(b => ({ label: b.label, act: "go:" + b.path, on: b.path === a.dir }));
        const mine = a.places.isFav(a.dir) ? [{ label: qsTr("Remove from bookmarks"), act: "unfav:" + a.dir, key: "Ctrl+B" }] : a.canFav ? [{ label: qsTr("Add to bookmarks"), act: "fav:" + a.dir, key: "Ctrl+B" }] : [];
        return (list.length ? list : [{ label: qsTr("No bookmarks yet"), act: "" }]).concat(mine.length ? [{ sep: true }] : [], mine);
    }
    function others() {
        const places = area.all.filter(p => !area.shown.includes(p)).map(p => ({ label: p.label, act: "go:" + p.path, icon: p.icon }));
        const drives = area.loose ? bar.app.drives.list : [], usb = drives.filter(d => d.eject && d.mounted);
        return places.concat(places.length && drives.length ? [{ sep: true }] : [],
            drives.map(d => d.mounted ? { label: d.label + "  ·  " + qsTr("%1 free").arg(Format.human(d.free)), act: "go:" + d.path, icon: d.icon } : { label: d.label, act: "mount:" + d.dev, icon: d.icon }),
            usb.length ? [{ sep: true }] : [], usb.map(d => ({ label: qsTr("Eject “%1”").arg(d.label), act: "eject:" + d.dev, icon: "eject" })));
    }
}
