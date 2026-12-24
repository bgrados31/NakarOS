//@ pragma AppId org.nakar.calculator
import QtQuick
import Quickshell
import Quickshell.Io
import Nakar.Parts
import "nacre" as Nacre

// Calculator (`nakar app calculator`): calculations with a history list and unit conversion.
// Calculations are run by `nakar calculate`, the same engine the Launcher uses; here they are entered, saved, and reused.
AppWindow {
    id: win
    title: qsTr("Calculator")
    implicitWidth: 820; implicitHeight: 640
    minimumSize: Qt.size(300, 260)

    property string page: "sums"        // cuentas | medidas
    property string expr: ""
    property int caret: 0                  // input expression
    property string before: ""             // the calculation that produced the current input
    property var answer: null              // live preview while typing
    property string wrong: ""
    readonly property bool fresh: before !== ""      // just evaluated: a digit starts a new one, an operator continues with the result
    property var kinds: []                 // unit categories with their units
    property string comma: ","
    property string amount: "1"
    property var measured: ({})            // the value in each unit
    property bool ready: false
    readonly property alias prefs: prefs
    readonly property bool degrees: prefs.degreed
    readonly property var kind: kinds.find(k => k.id === prefs.family) || kinds[0] || null
    readonly property string unit: { const u = kind ? prefs.units[kind.id] : ""; return kind && kind.units.some(x => x.id === u) ? u : kind ? kind.start : ""; }

    function say(t, bad) { toast.show(t, bad); }
    function copy(t) { if (t) { copyText(t); say(qsTr("Copied: %1").arg(t)); } }

    // ---- Cuentas ----
    readonly property string signs: "+−×÷^%!"
    function tidy(t) { return t.replace(/\*/g, "×").replace(/\//g, "÷").replace(/-/g, "−").replace(comma === "," ? /\./g : /\u0000/g, comma); }
    function write(t, at) { before = ""; wrong = ""; expr = tidy(t); caret = Math.max(0, Math.min(expr.length, at)); }
    function put(t) {
        const over = fresh && !signs.includes(t[0]);
        const a = over ? "" : expr.slice(0, caret), b = over ? "" : expr.slice(caret);
        write(a + t + b, a.length + t.length);
    }
    function press(k) {
        if (k === "=") return solve();
        if (k === "C") { expr = ""; caret = 0; before = ""; wrong = ""; return; }
        if (k === "<") { if (fresh) return press("C"); if (caret > 0) write(expr.slice(0, caret - 1) + expr.slice(caret), caret - 1); return; }
        if (k === "()") {
            const a = fresh ? "" : expr.slice(0, caret), open = a.split("(").length - a.split(")").length;
            return put(open > 0 && /[\d)π!%]$/.test(a) ? ")" : "(");
        }
        put(k);
    }
    // "=": the result goes to the history list and stays in the input to continue from it
    function solve() {
        const q = expr.trim();
        if (!q || fresh) return;
        talk.ask("count", { q: q, degreed: degrees }, r => {
            if (q !== expr.trim()) return;
            if (!r.ok) { wrong = r.error; return; }
            prefs.list = [{ q: q, text: r.text, copy: r.copy, words: !!r.words }].concat(prefs.list.filter(x => x.q !== q)).slice(0, 60);
            if (r.words) { answer = r; return; }
            write(insertable(r.text), 999); before = q;
        });
    }
    function insertable(t) { return t.includes("×") ? "(" + t + ")" : t; }
    // From the list: after an operator, insert the result; otherwise, restore the whole calculation
    function reuse(it) {
        if (!it.words && !fresh && /[+−×÷^(]$/.test(expr.slice(0, caret).trim())) return put(insertable(it.text));
        write(it.q, it.q.length);
    }
    function clearList() { prefs.list = []; }
    onExprChanged: preview()
    onDegreesChanged: { preview(); if (fresh) before = ""; }
    function preview() {
        const q = expr.trim();
        if (!q) { answer = null; return; }
        talk.ask("count", { q: q, degreed: degrees }, r => { if (q === expr.trim()) answer = r.ok ? r : null; });
    }

    // ---- Medidas ----
    function setKind(id) { prefs.family = id; }
    function setUnit(id) { const u = Object.assign({}, prefs.units); u[kind.id] = id; prefs.units = u; }
    function convert() {
        const q = amount.trim(), u = unit;
        if (!u) return;
        if (!q) { measured = {}; return; }
        talk.ask("pass", { q: q, de: u }, r => { if (q === amount.trim() && u === unit) measured = r.ok ? r.units : {}; });
    }
    onAmountChanged: convert()
    onUnitChanged: convert()

    Talk { id: talk; command: win.nakar("calculate", "listen"); Component.onCompleted: ask("measures", {}, r => { if (r.ok) { win.comma = r.comma; win.kinds = r.items; } win.ready = true; }) }
    FileView {
        path: win.stateDir + "/nakar/calculator.json"
        blockLoading: true; atomicWrites: true; printErrors: false
        onAdapterUpdated: writeAdapter()
        JsonAdapter { id: prefs; property var list: []; property bool degreed: true; property string family: "length"; property var units: ({}) }
    }

    IpcHandler {
        target: "calculator"
        function open(page: string): void { win.page = page === "measures" ? "measures" : "sums"; }
        function status(): string { return JSON.stringify({ page: win.page, expr: win.expr, answer: win.answer ? win.answer.text : "", wrong: win.wrong, ready: win.ready }); }
    }

    Shortcut { sequences: ["Ctrl+Tab", "Ctrl+PgDown", "Ctrl+PgUp"]; onActivated: win.page = win.page === "sums" ? "measures" : "sums" }
    Shortcut { sequences: ["Ctrl+W", "Ctrl+Q"]; onActivated: win.quit() }

    Nacre.Face { id: face; app: win; anchors.fill: parent }
    Toast { id: toast; anchors.horizontalCenter: parent.horizontalCenter; y: parent.height - height - 22 }
}
