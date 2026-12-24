pragma Singleton
// Desktop sounds (brand/sounds): "notice", "message", "done", "error", "alarm", "timer", "step", and Nako's little sounds, "nako-…".
import QtQuick
import Quickshell

Singleton {
    readonly property bool able: !(Quickshell.env("PULSE_SERVER") ?? "").includes("nonexistent")      // in tests no sound plays
    // at night everything plays below half volume without touching system volume; alarms do not, since they must wake you. Without LC_ALL=C, in Spanish "0.45" is read as 0
    readonly property bool night: clock.hours >= 21 || clock.hours < 7
    readonly property real level: night ? .45 : 1
    function command(name, level) { return ["env", "LC_ALL=C", "pw-play", "--media-role=Notification", "--volume=" + (level ?? 1), decodeURIComponent(Qt.resolvedUrl("sounds/" + name + ".ogg").toString().replace("file://", ""))] }
    readonly property bool busy: ringing.running      // a notification just played
    Timer { id: ringing; interval: 700 }
    function play(name) { if (!name.startsWith("nako")) ringing.restart(); if (able) Quickshell.execDetached(command(name, level)) }
    SystemClock { id: clock; precision: SystemClock.Hours }
}
