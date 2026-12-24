import QtQuick
import Nakar.Parts

// A page thumbnail. Rendered when visible at its current size, and repainted if the page changes.
Item {
    id: mini
    required property var app
    property int page: 0
    property bool active: true
    readonly property var doc: app.doc
    readonly property string key: page + "|" + doc.stamp(page) + (app.night ? "n" : "") + "|" + (Math.ceil(width * Screen.devicePixelRatio / 60) * 60)
    property int job: 0
    property string got: ""
    function forget() { if (job) doc.drop(job); job = 0; got = ""; pic.source = ""; }
    onKeyChanged: { if (got.split("|")[0] !== String(page)) pic.source = ""; wait.restart(); }
    onActiveChanged: if (active) wait.restart(); else forget()
    onVisibleChanged: if (visible) wait.restart()
    Component.onCompleted: wait.restart()
    Component.onDestruction: if (job) doc.drop(job)
    Timer {
        id: wait; interval: 40
        onTriggered: {
            if (!mini.visible || !mini.active || mini.width < 4 || mini.key === mini.got || mini.doc.kind !== "pdf") return;
            if (mini.job) mini.doc.drop(mini.job);
            const key = mini.key, mine = mini.job = mini.doc.ask("paint", { page: mini.page, w: +key.split("|")[2], night: mini.app.night, low: true }, r => { if (mine !== mini.job) return; mini.job = 0; if (r.ok) { mini.got = key; pic.source = Format.url(r.file); } });
        }
    }
    Rectangle { anchors.fill: parent; anchors.margins: -1; color: mini.app.night ? "#101012" : "#ffffff"; border.width: 1; border.color: Theme.creamA(0.14) }
    Image { id: pic; anchors.fill: parent; cache: false; asynchronous: true; retainWhileLoading: true; smooth: true; mipmap: true }
}
