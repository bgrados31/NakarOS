// Window thumbnail: live video over PipeWire if available and, as an immediate fallback
// (minimized windows, environments without PipeWire, or balanced quality), ScreenShot2 capture.
// Keeps no streams or timers when `active` is false or the item is hidden.
import QtQuick
import Quickshell

Item {
    id: root
    property string uuid: ""
    property var nakar: null
    property bool active: visible
    property bool live: true
    readonly property bool liveReady: liveLoader.status === Loader.Ready && !!liveLoader.item && liveLoader.item.ready
    readonly property string shotSource: nakar && uuid ? (nakar.windows.thumbs[uuid] ?? "") : ""
    readonly property bool has: liveReady || shot.status === Image.Ready

    function request() {
        if (active && uuid && nakar && !liveReady) nakar.windows.requestThumb(uuid)
    }
    onUuidChanged: request()
    onActiveChanged: request()
    onNakarChanged: request()
    Component.onCompleted: request()

    Image {
        id: shot
        anchors.fill: parent
        visible: !root.liveReady && status === Image.Ready
        source: root.active ? root.shotSource : ""
        fillMode: Image.PreserveAspectFit
        asynchronous: true
        cache: false
        smooth: true
        mipmap: true
    }

    Loader {
        id: liveLoader
        anchors.fill: parent
        active: root.active && root.live && root.uuid !== ""
            && (!root.nakar || root.nakar.quality !== "light")
            && (root.nakar ? root.nakar.windows.pipewireOk : !(Quickshell.env("PIPEWIRE_REMOTE") ?? "").includes("nonexistent"))
        source: active ? Qt.resolvedUrl("ThumbLive.qml") : ""
        onLoaded: {
            item.uuid = Qt.binding(() => root.uuid)
            item.active = Qt.binding(() => root.active && root.live)
            item.failed.connect(() => { if (root.nakar) root.nakar.windows.pipewireOk = false })
        }
        onStatusChanged: {
            if (status === Loader.Error && root.nakar) root.nakar.windows.pipewireOk = false
        }
    }
}
