import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Icon or screenshot image requested on demand from the bounded Rust cache only while visible.
Item {
    id: box
    required property var app
    property string sourceUrl: ""
    property string fallbackText: ""
    property string fallbackIcon: "app"
    property color tint: Theme.accentText
    property int fillMode: Image.PreserveAspectFit
    property int decodeWidth: 160
    property real radius: 0
    property bool diamondFallback: false
    property bool round: false           // a screenshot: fills the box with rounded corners
    readonly property int status: round ? pic.item ? pic.item.status : Image.Null : img.status

    property string resolved: ""
    property int reqId: 0

    function loadNow() {
        const u = sourceUrl || "";
        if (!u) { resolved = ""; return; }
        if (u.startsWith("file://")) { resolved = u; return; }
        if (u.startsWith("/")) { resolved = Format.url(u); return; }
        if (!u.startsWith("http://") && !u.startsWith("https://")) { resolved = ""; return; }
        const cached = app.imgCache[u];
        if (cached) { resolved = cached; return; }
        if (!visible) return;
        cancelReq();
        reqId = app.fetchImage(u, localUrl => {
            if (box.sourceUrl === u) box.resolved = localUrl;
            box.reqId = 0;
        });
    }
    function cancelReq() {
        if (reqId > 0) { app.cancelImage(reqId); reqId = 0; }
    }

    onSourceUrlChanged: { resolved = ""; loadNow(); }
    onVisibleChanged: if (visible && !resolved && sourceUrl) loadNow(); else if (!visible) cancelReq();
    Component.onCompleted: loadNow()
    Component.onDestruction: cancelReq()

    Image {
        id: img
        anchors.fill: parent
        source: box.round ? "" : box.resolved
        sourceSize.width: box.decodeWidth
        fillMode: box.fillMode
        asynchronous: true
        smooth: true
        mipmap: true
        cache: true
        visible: status === Image.Ready
    }
    Loader { id: pic; anchors.fill: parent; active: box.round; sourceComponent: RoundImage { source: box.resolved; radius: box.radius; pixels: box.decodeWidth } }
    // Clean fallback while loading or when there is no icon
    Item {
        anchors.fill: parent
        visible: box.status !== Image.Ready
        Rectangle {
            visible: box.diamondFallback
            anchors.centerIn: parent
            width: Math.min(parent.width, parent.height) * 0.64; height: width
            rotation: 45
            color: Theme.dark ? Qt.rgba(0, 0, 0, 0.25) : Theme.creamA(0.08)
            border.width: 2; border.color: Theme.fade(box.tint, 0.7)
            Text {
                anchors.centerIn: parent; rotation: -45
                text: (box.fallbackText || "?").charAt(0).toUpperCase()
                color: Theme.cream; font.family: Theme.display; font.pixelSize: Math.max(14, Math.round(parent.width * 0.45))
            }
        }
        Rectangle {
            visible: !box.diamondFallback
            anchors.fill: parent
            radius: box.radius > 0 ? box.radius : Math.min(parent.width, parent.height) * 0.24
            color: Theme.fade(box.tint, Theme.dark ? 0.16 : 0.12)
            VIcon {
                visible: !box.fallbackText
                anchors.centerIn: parent
                name: box.fallbackIcon; size: Math.max(16, Math.min(parent.width, parent.height) * 0.48)
                color: box.tint
            }
            Text {
                visible: !!box.fallbackText
                anchors.centerIn: parent
                text: (box.fallbackText || "?").charAt(0).toUpperCase()
                color: box.tint; font.family: Theme.display
                font.pixelSize: Math.max(14, Math.round(Math.min(parent.width, parent.height) * 0.46))
                font.weight: Font.Bold
            }
        }
    }
}
