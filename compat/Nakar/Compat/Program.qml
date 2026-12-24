pragma Singleton
// The `nakar` program, which does what each theme's scripts used to do.
import QtQuick
import Quickshell

Singleton {
    readonly property string bin: Quickshell.env("NAKAR_BIN") || "nakar"
    function order(...args) { return [bin].concat(args.map(String)) }
}
