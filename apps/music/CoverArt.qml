import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Cover art cached locally by the engine (never makes direct HTTP requests from QML; respects User-Agent: nakar).
Item {
    id: art
    required property var app
    property string cover: ""
    property string seed: ""
    property string icon: "music"
    property real radius: Theme.r(14)
    property int pixels: 320
    property string resolved: ""
    property int reqId: 0

    function load() {
        if (reqId > 0) { app.cancelReq(reqId); reqId = 0; }
        const c = cover || "";
        if (!c) { resolved = ""; return; }
        if (c.startsWith("file://")) { resolved = c; return; }
        if (!c.startsWith("http://") && !c.startsWith("https://")) {
            resolved = Format.url(c);
            return;
        }
        const hit = app.cachedCover(c);
        if (hit) { resolved = hit; return; }
        resolved = "";
        reqId = app.fetchCover(c, localUrl => {
            if (art.cover === c) art.resolved = localUrl;
            art.reqId = 0;
        });
    }

    onCoverChanged: load()
    Component.onCompleted: load()
    Component.onDestruction: if (reqId > 0) app.cancelReq(reqId)

    RoundImage {
        anchors.fill: parent
        radius: art.radius
        pixels: art.pixels
        source: art.resolved
        seed: art.seed
        icon: art.icon
    }
}
