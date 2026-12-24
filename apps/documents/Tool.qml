import QtQuick

// The active tool and how each writes. Empty `name`: normal cursor, which selects text and moves items.
QtObject {
    id: tool
    required property var prefs
    property string name: ""
    readonly property var colors: ["#ffd84a", "#7ddb8a", "#6fc3ff", "#ff8fb8", "#ff9f5a", "#e5383b", "#2f6bd8", "#1c1c1f"]
    readonly property var defaults: ({ mark: "#ffd84a", under: "#e5383b", strike: "#e5383b", note: "#ffd84a", text: "#1c1c1f", pen: "#2f6bd8", brush: "#ffd84a",
                                       rect: "#e5383b", ellipse: "#e5383b", line: "#e5383b", arrow: "#e5383b", sign: "#1c1c1f" })
    readonly property var widths: ({ pen: 2, brush: 12, rect: 2, ellipse: 2, line: 2, arrow: 2 })
    readonly property string color: colorOf(name)
    readonly property real width: name ? (prefs.get("thick") || {})[name] || widths[name] || 2 : 2       // in page points
    readonly property real size: prefs.get("textSize") || 12
    readonly property color ink: name === "brush" ? Qt.alpha(color, 0.45) : color
    function colorOf(n) { return (prefs.get("inks") || {})[n] || defaults[n] || "#1c1c1f"; }
    function setColor(c) { if (!name) return; const m = Object.assign({}, prefs.get("inks")); m[name] = c; prefs.set("inks", m); }
    function setWidth(w) { const m = Object.assign({}, prefs.get("thick")); m[name] = w; prefs.set("thick", m); }
    readonly property bool colored: name !== "" && name !== "erase" && name !== "image"
    readonly property bool thick: ["pen", "brush", "rect", "ellipse", "line", "arrow"].indexOf(name) >= 0
    readonly property var labels: ({ mark: qsTr("Highlight"), under: qsTr("Underline"), strike: qsTr("Strikethrough"), note: qsTr("Note"), text: qsTr("Text"), pen: qsTr("Pen"), brush: qsTr("Highlighter"), rect: qsTr("Rectangle"),
                                     ellipse: qsTr("Ellipse"), line: qsTr("Line"), arrow: qsTr("Arrow"), sign: qsTr("Signature"), erase: qsTr("Delete"), image: qsTr("Image") })
}
