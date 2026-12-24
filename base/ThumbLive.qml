// Live thumbnail stream from KWin via PipeWire.
// Only requests a stream while `active` is true and `uuid` is non-empty: 0 % while idle.
import QtQuick
import org.kde.pipewire as PipeWire
import org.kde.taskmanager as TM

Item {
    id: root
    property string uuid: ""
    property bool active: true
    signal failed()
    readonly property bool ready: preview.ready && root.active && root.uuid !== ""
    readonly property size streamSize: preview.streamSize

    TM.ScreencastingRequest {
        id: asks
        uuid: root.active ? root.uuid : ""
    }
    PipeWire.PipeWireSourceItem {
        id: preview
        anchors.fill: parent
        objectSerial: asks.objectSerial
        nodeId: asks.objectSerial > 0 ? 0 : asks.nodeId
        onStateChanged: {
            if (state === PipeWire.PipeWireSourceItem.Error) root.failed()
        }
    }
}
