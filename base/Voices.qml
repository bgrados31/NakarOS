// Who is talking in a call: the person and, by its sound, each app that has the microphone. For a theme that lights something up when
// somebody speaks. Only while such a view watches and an app is listening: opening the microphone otherwise would be spying on it.
import QtQuick
import Quickshell
import Quickshell.Services.Pipewire

Scope {
    id: root
    required property var sound              // nakar.system.sound
    required property var source             // the microphone, and the sounds that are playing, as PipeWire has them
    required property var playing
    required property var named              // the name of the app of one of them
    property var watchers: []
    function watch(who, on) { const rest = watchers.filter(w => w !== who); watchers = on ? rest.concat([who]) : rest }

    readonly property bool live: watchers.length > 0 && sound.micBusy
    readonly property bool mine: me.open
    property var others: []                  // the ids, as in `sound.streams`, of those where somebody is talking
    // Quickshell cannot measure a sound of a single channel: it complains on every piece of it
    function measurable(n) { return (n?.audio?.channels?.length ?? 0) > 1 }

    // Opens after three loud peaks in a row (a key is one or two), stays open between words, and learns how loud the room is on its own
    component Gate: PwNodePeakMonitor {
        id: gate
        property bool open: false
        property real room: .1
        property int run: 0
        enabled: !!node
        onNodeChanged: { open = false; run = 0 }
        onPeakChanged: {
            room = peak < room ? peak : room + (peak - room) * .002
            const loud = Math.max(.26, room + .14)
            run = peak >= loud ? run + 1 : 0
            if (run >= 3) open = true
            if (open && peak >= loud - .06) hold.restart()
        }
        readonly property Timer hold: Timer { interval: 350; onTriggered: gate.open = false }
    }
    Gate { id: me; node: root.live && !root.sound.micMuted && root.measurable(root.source) ? root.source : null }
    Instantiator {
        model: root.live ? root.playing.filter(n => root.measurable(n) && root.sound.micApps.includes(root.named(n))) : []
        delegate: Gate {
            required property var modelData
            node: modelData
            onOpenChanged: root.others = root.others.filter(i => i !== modelData.id).concat(open ? [modelData.id] : [])
            Component.onDestruction: root.others = root.others.filter(i => i !== modelData?.id)
        }
    }
}
