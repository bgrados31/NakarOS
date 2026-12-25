// What a theme's own view knows of the lock and sign-in screens, and what it can ask of them (docs/create-a-theme.md, «The lock screen»).
// Never the password: who types it, who checks it and who lets the person in is always NakarOS. The same file for both screens.
import QtQuick

QtObject {
    property string place: "lock"           // "lock" | "login"
    property string choice: ""              // which one of the theme's `lock.choices`
    property string quality: "balanced"     // "complete" | "balanced" | "light"
    property bool animated: true

    // Who, and on which computer
    property string person: ""
    property string picture: ""
    property string host: ""
    property int people: 1                  // more than one, only when signing in: `nextPerson()`
    property string session: ""             // the desktop they enter, when there are several: `nextSession()`

    property date now: new Date()
    property date since: new Date()         // when it was locked
    property bool twelve: false

    // The password: how much is written, and what is happening with it
    property int typed: 0
    property bool checking: false
    property bool ready: false              // no password is needed: `enter()` and in
    property bool wrong: false
    property string said: ""                // what to tell the person, already in their language
    property bool caps: false
    property bool finger: false             // there is a fingerprint reader waiting
    property bool touching: false           // and a finger on it, right now
    signal refused(bool finger)
    signal granted()

    property string keyboard: ""            // its short name, "ES"
    property string keyboardName: ""        // the whole one
    property int keyboards: 1

    property var battery: null              // {level: 0..100, charging}
    property var music: null                // {title, artist, playing, progress: 0..1, canPrevious, canNext}

    property bool canSleep: false
    property bool canRestart: false
    property bool canOff: false

    // The theme's translations of its texts with the note `lock`
    property var words: ({})
    function text(said) { return words[said] || said }

    // Each screen says how
    function enter() {}
    function clear() {}
    function focus() {}
    function nextPerson() {}
    function nextSession() {}
    function nextKeyboard() {}
    function screenKeyboard() {}
    function sleep() {}
    function restart() {}
    function off() {}
    function previous() {}
    function toggle() {}
    function next() {}
}
