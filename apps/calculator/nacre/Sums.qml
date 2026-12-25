import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Calculations: input, keypad, and history list. With room, functions appear too; in a short window,
// the keypad moves to the side, and if it still does not fit, use the keyboard.
Item {
    id: sums
    required property var app
    property bool wide: false
    property bool listOpen: false
    signal reused()
    readonly property real gap: Theme.gutter
    readonly property real listW: wide ? Math.max(280, Math.min(460, Math.round(width * 0.32))) : 0
    readonly property real padArea: width - (wide ? listW + Theme.rim : 0)
    readonly property bool low: height < 360
    readonly property bool beside: low && padArea >= 440             // display on the left and keypad on the right
    readonly property real screenH: beside ? height : low ? (height - 5 * (28 + gap) >= 96 ? height - 5 * (28 + gap) : height) : Math.max(120, Math.min(170, Math.round(height * 0.25)))
    readonly property real screenW: beside ? Math.floor((padArea - Theme.rim) / 2) : padArea
    readonly property bool more: !beside && padArea >= 520           // with functions
    readonly property real padW: beside ? padArea - screenW - Theme.rim : padArea
    readonly property real padH: beside ? height : height - screenH - gap
    readonly property bool typing: padH < 5 * 26 + 4 * gap           // no room for the keypad
    readonly property var functions: [
        { label: qsTr("sin"), put: "sen(" }, { label: "cos", put: "cos(" }, { label: "tan", put: "tan(" },
        { label: qsTr("sin") + "⁻¹", put: "asen(", tip: qsTr("The angle with that sine") }, { label: "cos⁻¹", put: "acos(", tip: qsTr("The angle with that cosine") }, { label: "tan⁻¹", put: "atan(", tip: qsTr("The angle with that tangent") },
        { label: "√", put: "√(", tip: qsTr("Square root") }, { label: "x²", put: "^2", tip: qsTr("Squared") }, { label: "xʸ", put: "^", tip: qsTr("To the power of") },
        { label: "ln", put: "ln(", tip: qsTr("Natural logarithm") }, { label: "log", put: "log(", tip: qsTr("Base 10 logarithm") }, { label: "n!", put: "!", tip: qsTr("Factorial") },
        { label: "π", put: "π" }, { label: "e", put: "e" }, { label: app.degrees ? qsTr("Degrees") : qsTr("Radians"), act: "angle", tip: qsTr("How angles are measured") }]
    readonly property var basics: [
        { label: "C", kind: "sign", act: "C", tip: qsTr("Clear all  ·  Esc") }, { label: "( )", kind: "sign", act: "()", tip: qsTr("Parentheses") }, { label: "%", kind: "sign", tip: qsTr("Percent") }, { label: "÷", kind: "sign" },
        { label: "7" }, { label: "8" }, { label: "9" }, { label: "×", kind: "sign" },
        { label: "4" }, { label: "5" }, { label: "6" }, { label: "−", kind: "sign" },
        { label: "1" }, { label: "2" }, { label: "3" }, { label: "+", kind: "sign" },
        { label: "0" }, { label: app.comma }, { icon: "backspace", act: "<", tip: qsTr("Delete") }, { label: "=", kind: "equal", act: "=" }]
    function hit(k) {
        if (k.act === "angle") app.prefs.degreed = !app.prefs.degreed;
        else app.press(k.act || k.put || k.label);
        input.forceActiveFocus();
    }

    // ── input ──
    Item {
        id: screen
        objectName: sums.wide || sums.beside ? "edge" : "wide"
        width: sums.screenW; height: sums.screenH
        Slab { anchors.fill: parent; radius: Theme.r(26); objectName: ""; focused: input.activeFocus }
        MouseArea { anchors.fill: parent; cursorShape: Qt.IBeamCursor; onPressed: ev => { input.forceActiveFocus(); ev.accepted = false; } }
        Say { x: 20; y: 14; width: parent.width - 40; horizontalAlignment: Text.AlignRight; elide: Text.ElideLeft; quiet: true; size: 15; text: sums.app.fresh ? sums.app.before + " =" : "" }
        TextInput {
            id: input
            x: 20; width: parent.width - 40; anchors.verticalCenter: parent.verticalCenter
            horizontalAlignment: TextInput.AlignRight; clip: true; selectByMouse: true
            maximumLength: 200
            color: Theme.cream; selectionColor: Theme.fade(Theme.red, 0.28); selectedTextColor: Theme.cream
            font { family: Theme.display; weight: 640; pixelSize: Math.max(22, Math.min(46, sums.screenH * 0.32, width / Math.max(1, text.length) * 1.75)) }
            focus: true
            Component.onCompleted: { text = sums.app.expr; forceActiveFocus(); }
            onTextEdited: sums.app.write(text, cursorPosition)
            onCursorPositionChanged: if (text === sums.app.expr) sums.app.caret = cursorPosition
            Connections {
                target: sums.app
                function onExprChanged() { input.sync(); }
                function onCaretChanged() { input.sync(); }
                function onPageChanged() { if (sums.app.page === "sums") input.forceActiveFocus(); }
            }
            function sync() { const at = sums.app.caret; if (text !== sums.app.expr) text = sums.app.expr; if (cursorPosition !== at) cursorPosition = at; }
            Keys.onPressed: ev => {
                const app = sums.app, t = ev.text;
                if (ev.key === Qt.Key_Return || ev.key === Qt.Key_Enter || t === "=") app.solve();
                else if (ev.key === Qt.Key_Escape) app.press("C");
                else if (ev.matches(StandardKey.Copy) && !selectedText) app.copy(app.fresh ? app.expr : app.answer ? app.answer.text : app.expr);
                else if (app.fresh && ev.key === Qt.Key_Backspace) app.press("C");
                else if (app.fresh && t.length === 1 && t >= " " && !(ev.modifiers & (Qt.ControlModifier | Qt.AltModifier))) app.put(app.tidy(t));
                else return;
                ev.accepted = true;
            }
        }
        Say { visible: input.text === ""; anchors.right: input.right; anchors.rightMargin: 4; anchors.verticalCenter: input.verticalCenter; title: true; size: Math.min(46, sums.screenH * 0.32); strong: 640; color: Theme.creamA(0.28); text: "0" }
        Say {
            id: result
            x: copy.visible ? 60 : 20; width: parent.width - x - 20; anchors.bottom: parent.bottom; anchors.bottomMargin: 14
            horizontalAlignment: Text.AlignRight
            size: 18; strong: 640; color: sums.app.wrong ? Theme.danger : Theme.accentText
            text: sums.app.wrong || (sums.app.fresh || !sums.app.answer || sums.app.answer.text === sums.app.expr ? "" : "= " + sums.app.answer.text)
        }
        RoundButton {
            id: copy
            visible: !!sums.app.answer
            x: 12; anchors.bottom: parent.bottom; anchors.bottomMargin: 8
            icon: "copy"; tip: qsTr("Copy the result  ·  Ctrl+C"); onClicked: { sums.app.copy(sums.app.answer.text); input.forceActiveFocus(); }
        }
    }

    // ── keypad ──
    Item {
        id: pad
        visible: !sums.typing && !(sums.listOpen && !sums.wide)
        x: sums.beside ? sums.screenW + Theme.rim : 0; y: sums.beside ? 0 : sums.screenH + sums.gap
        width: sums.padW; height: sums.padH
        readonly property int cols: sums.more ? 7 : 4
        readonly property real keyH: (height - 4 * sums.gap) / 5
        Repeater {
            model: sums.more ? sums.functions : []
            PadKey {
                required property var modelData
                required property int index
                x: pad.colX(index % 3); y: pad.rowY(Math.floor(index / 3)); width: pad.keyW; height: pad.rowH
                kind: "more"; label: modelData.label; tip: modelData.tip || ""; onClicked: sums.hit(modelData)
            }
        }
        Repeater {
            model: sums.basics
            PadKey {
                required property var modelData
                required property int index
                x: pad.colX(index % 4 + (sums.more ? 3 : 0)); y: pad.rowY(Math.floor(index / 4)); width: pad.keyW; height: pad.rowH
                objectName: sums.beside ? "" : "edge"; kind: modelData.kind || "number"; label: modelData.label || ""; icon: modelData.icon || ""; tip: modelData.tip || ""; onClicked: sums.hit(modelData)
            }
        }
        readonly property int keyW: Math.floor((width - sums.gap * (cols - 1)) / cols)
        readonly property int rowH: Math.floor(keyH)
        function colX(c) { return Math.round(c * (keyW + (width - cols * keyW) / (cols - 1))); }
        function rowY(r) { return Math.round(r * (rowH + (height - 5 * rowH) / 4)); }
    }

    // ── past calculations ──
    Item {
        id: past
        visible: sums.wide || sums.listOpen
        objectName: sums.wide ? "panel" : "wide"
        x: sums.wide ? sums.width - width : 0; y: sums.wide ? 0 : sums.beside ? 0 : sums.screenH + sums.gap
        width: sums.wide ? sums.listW : sums.width; height: sums.height - y
        Slab { anchors.fill: parent; radius: Theme.r(26); objectName: "" }
        Say { id: head; x: 20; y: 16; height: 26; verticalAlignment: Text.AlignVCenter; title: true; size: 18; text: qsTr("Past calculations") }
        RoundButton { visible: sums.app.prefs.list.length > 0; anchors.right: parent.right; anchors.rightMargin: 12; y: 11; icon: "trash"; tip: qsTr("Clear the list"); onClicked: sums.app.clearList() }
        ListView {
            id: list
            x: 8; width: parent.width - 16; y: 54; height: parent.height - y - 8
            clip: true; boundsBehavior: Flickable.StopAtBounds; spacing: 2
            model: sums.app.prefs.list
            delegate: Item {
                id: row
                required property var modelData
                required property int index
                width: list.width; height: 60
                Accessible.role: Accessible.Button; Accessible.name: modelData.q + " = " + modelData.text
                Rectangle { anchors.fill: parent; radius: Theme.r(18); color: Theme.creamA(mouse.containsMouse ? 0.07 : 0) }
                Say { x: 12; y: 9; width: parent.width - 24; horizontalAlignment: Text.AlignRight; elide: Text.ElideLeft; quiet: true; size: 13; text: row.modelData.q + " =" }
                Say { x: 12; y: 28; width: parent.width - 24; horizontalAlignment: Text.AlignRight; size: 18; strong: 660; text: row.modelData.text }
                MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { sums.app.reuse(row.modelData); sums.reused(); input.forceActiveFocus(); } }
            }
        }
        ScrollBar { target: list; x: parent.width - 10; y: list.y; height: list.height - 12 }
        Column {
            visible: !sums.app.prefs.list.length && parent.height > 150
            anchors.left: parent.left; anchors.right: parent.right; anchors.margins: 20; y: 58; spacing: 8
            Say { width: parent.width; wrapMode: Text.Wrap; quiet: true; size: 14; lineHeight: 1.2; text: qsTr("They are kept here. Click one to use it again.") }
            Say { width: parent.width; wrapMode: Text.Wrap; quiet: true; size: 14; lineHeight: 1.2; text: qsTr("It also understands “15% of 240”, “10 km to miles” and “today + 45 days”.") }
        }
    }
}
