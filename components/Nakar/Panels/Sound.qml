// Output device, input device, and per-app volume.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

PanelPage {
    id: root
    readonly property var s: nakar ? nakar.system.sound : null
    title: qsTr("Sound")
    component GroupTitle: Say { leftPadding: 14; topPadding: 6; quiet: true; size: 13; strong: 640 }
    GroupTitle { text: qsTr("Output") }
    Repeater { model: root.s ? root.s.outputs : []; ItemRow { required property var modelData; icon: /auric|head|buds/i.test(modelData.name) ? "headset" : "speaker"; title: modelData.name; chosen: modelData.current; onTouches: root.s.pickOutput(modelData.id) } }
    GroupTitle { visible: !!root.s && root.s.inputs.length > 0; text: qsTr("Input", "audio") }
    Repeater { model: root.s ? root.s.inputs : []; ItemRow { required property var modelData; icon: "mic"; title: modelData.name; chosen: modelData.current; onTouches: root.s.pickInput(modelData.id) } }
    Gauge { visible: !!root.s && root.s.micPresent; width: parent.width; icon: "mic"; value: root.s?.micVolume ?? 0; off: root.s?.micMuted ?? false; onSets: v => root.s.setMic(v); onTouches: root.s.toggleMic() }
    GroupTitle { visible: !!root.s && root.s.streams.length > 0; text: qsTr("Applications") }
    Repeater {
        model: root.s ? root.s.streams.map(x => x.id) : []
        Item {
            id: one
            required property var modelData
            readonly property var it: root.s.streams.find(x => x.id === modelData) ?? {name: "", volume: 0}
            width: parent.width; height: 50
            Say { x: 14; width: parent.width - 80; text: one.it.name }
            Say { anchors { right: parent.right; rightMargin: 14 } quiet: true; size: 13; text: qsTr("%1%").arg(Math.round(one.it.volume * 100)) }
            Vessel { x: 14; y: 22; width: parent.width - 28; value: one.it.volume; onMoved: v => root.s.setStream(one.modelData, v) }
        }
    }
}
