import QtQuick
import Quickshell.Io
import "Format.js" as Format

// Copy text or files to the clipboard. Passed via stdin, not as an argument, so an entire document fits.
Process {
    id: copier
    property string what: ""
    property string kind: "text/plain"
    function text(t) { put(String(t), "text/plain"); }
    function paths(list) { put(list.map(p => Format.url(p)).join("\r\n") + "\r\n", "text/uri-list"); }
    function put(t, type) { running = false; what = t; kind = type; stdinEnabled = true; running = true; }
    command: ["wl-copy", "-t", kind]
    onStarted: { write(what); stdinEnabled = false; what = ""; }
}
