import QtQuick
import Quickshell
import Quickshell.Io

// Nako's speaking sound: a few notes at the start of each sentence, no words. Computed by `nakar voice chat` and silenced with `hush()`.
Scope {
    id: root
    required property string bin             // the `nakar` program
    property string style: "drop"            // one of `styles`
    property real pitch: 1
    property real volume: .6
    property string last: ""                 // the last thing it said, for tests
    readonly property bool able: !(Quickshell.env("PULSE_SERVER") ?? "").includes("nonexistent")      // in tests no sound plays
    readonly property list<string> styles: ["drop", "crystal", "wood", "whisper"]

    function say(text, style) {
        last = text
        if (!able || !text || volume <= 0) return
        voice.running = false
        voice.command = [bin, "voice", "chat", JSON.stringify({text: text, style: styles.includes(style || root.style) ? style || root.style : styles[0], shade: pitch, volume: volume})]
        voice.running = true
    }
    function hush() { voice.running = false }
    Process { id: voice }
}
