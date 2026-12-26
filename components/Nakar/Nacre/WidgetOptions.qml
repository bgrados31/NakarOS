import QtQuick
import Nakar.Parts

// A widget's options, rendered from its card (widget.json): {id, label, type: toggle | choice | number | text, default, choices, min, max, step}.
// Used by the desktop when placing it, and by settings.
Column {
    id: root
    property var schema: []
    property var values: ({})
    readonly property bool typing: { for (let i = 0; i < rows.count; i++) if (rows.itemAt(i)?.item?.typing) return true; return false }
    signal changed(var values)
    function get(o) { return values?.[o.id] ?? o.default }
    function put(o, v) { changed(Object.assign({}, values, {[o.id]: v})) }
    Repeater {
        id: rows
        model: root.schema
        Loader {
            id: row
            required property var modelData
            width: root.width
            sourceComponent: ({toggle: yes, choice: pick, number: amount, text: words})[modelData.type] ?? null
            Component { id: yes; Toggle { text: row.modelData.label; on: root.get(row.modelData) === true; onToggled: root.put(row.modelData, !on) } }
            Component {
                id: pick
                FieldRow {
                    text: row.modelData.label
                    Segments { even: true; pad: 10; options: row.modelData.choices; current: String(root.get(row.modelData) ?? ""); onPicked: id => root.put(row.modelData, id) }
                }
            }
            Component {
                id: amount
                FieldRow {
                    readonly property real lo: row.modelData.min ?? 0
                    readonly property real hi: row.modelData.max ?? 100
                    readonly property real by: row.modelData.step ?? 1
                    text: row.modelData.label; value: String(root.get(row.modelData) ?? lo)
                    Vessel { width: 140; live: false; value: Math.max(0, Math.min(1, ((root.get(row.modelData) ?? parent.parent.lo) - lo) / (hi - lo))); onMoved: v => root.put(row.modelData, Math.round((lo + v * (hi - lo)) / by) * by) }
                }
            }
            Component {
                id: words
                FieldRow {
                    readonly property bool typing: write.activeFocus
                    text: row.modelData.label
                    Rectangle {
                        width: 180; height: 32; radius: Theme.r(16); color: Theme.creamA(.08); border { width: write.activeFocus ? 1.5 : 0; color: Theme.fade(Theme.red, .7) }
                        HoverHandler { cursorShape: Qt.IBeamCursor }
                        TapHandler { onTapped: write.forceActiveFocus() }
                        TextInput {
                            id: write
                            anchors { fill: parent; leftMargin: 12; rightMargin: 12 } verticalAlignment: TextInput.AlignVCenter; clip: true; selectByMouse: true
                            text: root.get(row.modelData) ?? ""; maximumLength: row.modelData.max ?? 80
                            color: Theme.cream; selectionColor: Theme.red; selectedTextColor: Theme.redText; font { family: Theme.ui; pixelSize: 13 }
                            onEditingFinished: if (text !== (root.get(row.modelData) ?? "")) root.put(row.modelData, text)
                        }
                    }
                }
            }
        }
    }
}
