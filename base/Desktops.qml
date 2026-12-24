// KWin virtual desktops: reactive reading via VirtualDesktopInfo and management over D-Bus via `nakar`.
import QtQuick
import Quickshell
import Quickshell.Io
import org.kde.taskmanager as TM

Scope {
    id: root
    required property var windows
    readonly property string bin: Quickshell.env("NAKAR_BIN") || "nakar"

    TM.VirtualDesktopInfo { id: vdi }

    readonly property string current: String(vdi.currentDesktop ?? "")
    readonly property int count: Math.max(1, vdi.numberOfDesktops)
    // [{id, name, position, current, count}]
    readonly property var list: {
        const ids = vdi.desktopIds ?? []
        const names = vdi.desktopNames ?? []
        const cur = current
        const wins = windows?.list ?? []
        return ids.map((rawId, pos) => {
            const id = String(rawId)
            const n = wins.filter(w => w.allDesktops || (w.desktops ?? []).includes(id)).length
            return { id: id, name: names[pos] || ("Escritorio " + (pos + 1)), position: pos, current: id === cur, count: n }
        })
    }

    property var pendingCallbacks: ({})
    property int reqSeq: 0

    function run(args, cb) {
        if (!cb) {
            Quickshell.execDetached([bin, "desktop", "desktops"].concat(args))
            return
        }
        const proc = runnerComp.createObject(root, { args: args, callback: cb })
        proc.running = true
    }

    Component {
        id: runnerComp
        Process {
            property var args: []
            property var callback: null
            command: [root.bin, "desktop", "desktops"].concat(args)
            stdout: StdioCollector {
                onStreamFinished: {
                    let res = { ok: false }
                    try { res = JSON.parse(text) } catch (e) {}
                    if (callback) callback(res)
                }
            }
            onExited: destroy()
        }
    }

    function switchTo(id) {
        if (id && id !== current) run(["change", String(id)])
    }
    function create(name, cb) {
        const args = name && String(name).trim() ? ["create", String(name).trim()] : ["create"]
        run(args, cb)
    }
    function remove(id) {
        if (count <= 1 || !id) return
        run(["remove", String(id)])
    }
    function rename(id, name) {
        const clean = String(name ?? "").trim()
        if (!id || !clean) return
        run(["rename", String(id), clean])
    }
    function moveWindow(row, id) {
        if (windows) windows.moveToDesktop(row, String(id))
    }
    function snapshot() {
        return list.map(d => ({ id: d.id, name: d.name, position: d.position, current: d.current, count: d.count }))
    }
}
