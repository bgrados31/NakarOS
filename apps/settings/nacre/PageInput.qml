import QtQuick
import Nakar.Parts
import Nakar.Nacre
import ".."

// Pages 9 and 10 in Nacre: Input (Keyboard, Mouse, Touchpad, Touch/Tablet) and Keyboard Shortcuts.
// All with Pairs + ASection + FieldRow/Toggle/PickRow (48 px rows) and Segments { even: true }.
Column {
    id: root
    property var app: null
    property bool slim: false
    property bool low: false

    width: parent ? parent.width : 600
    spacing: 24

    readonly property bool isInput: !app || app.pageId === "input"
    readonly property var ent: app && app.be && app.be.input ? app.be.input : ({})
    readonly property var kb: ent.keyboard || ({})
    readonly property var ms: ent.mouse || ({})
    readonly property var tp: ent.touchpad || ({})
    readonly property var ts: ent.touchscreen || ({})
    readonly property var tb: ent.tablet || ({})
    readonly property var at: app && app.be && app.be.shortcuts ? app.be.shortcuts : ({})

    property string shortcutFilter: ""
    property bool listeningFilter: false
    property var editingShortcut: null

    function layoutName(code) {
        var avail = kb.available || [];
        for (var i = 0; i < avail.length; i++) {
            if (avail[i].id === code || avail[i].code === code) return avail[i].name || code;
        }
        return code;
    }

    function applyLayouts(nextLayouts, nextVariants, msg) {
        if (!nextLayouts.length) return;
        root.app.applyChange("input", "apply", {
            keyboard: { layouts: nextLayouts, variants: nextVariants }
        }, null, msg);
    }

    function speedLabel(v) {
        var n = Number(v) || 0;
        if (n <= -0.5) return qsTr("Very slow");
        if (n < -0.1) return qsTr("Slower");
        if (n <= 0.1) return qsTr("Normal");
        if (n < 0.5) return qsTr("Faster");
        return qsTr("Very fast");
    }

    function repeatLabel(r) {
        var n = Number(r) || 25;
        if (n <= 18) return qsTr("Slow");
        if (n >= 38) return qsTr("Fast", "repeat");
        return qsTr("Normal");
    }

    function composeLabel(v) {
        if (v === "compose:ralt") return qsTr("Right Alt");
        if (v === "compose:menu") return qsTr("Menu key");
        if (v === "compose:caps") return qsTr("Caps Lock");
        if (v === "compose:rctrl") return qsTr("Right Ctrl");
        return qsTr("Disabled", "compose key");
    }

    // untranslated: from here
    function keyEventToCombo(ev) {
        var k = ev.key;
        if (k === Qt.Key_Control || k === Qt.Key_Shift || k === Qt.Key_Alt || k === Qt.Key_Meta) return "";
        var parts = [];
        if (ev.modifiers & Qt.MetaModifier) parts.push("Meta");
        if (ev.modifiers & Qt.ControlModifier) parts.push("Ctrl");
        if (ev.modifiers & Qt.AltModifier) parts.push("Alt");
        if (ev.modifiers & Qt.ShiftModifier) parts.push("Shift");
        var name = "";
        if (k >= Qt.Key_A && k <= Qt.Key_Z) name = String.fromCharCode(k);
        else if (k >= Qt.Key_0 && k <= Qt.Key_9) name = String.fromCharCode(k);
        else if (k >= Qt.Key_F1 && k <= Qt.Key_F12) name = "F" + (k - Qt.Key_F1 + 1);
        else if (k === Qt.Key_Space) name = "Space";
        else if (k === Qt.Key_Return || k === Qt.Key_Enter) name = "Return";
        else if (k === Qt.Key_Tab) name = "Tab";
        else if (k === Qt.Key_Left) name = "Left";
        else if (k === Qt.Key_Right) name = "Right";
        else if (k === Qt.Key_Up) name = "Up";
        else if (k === Qt.Key_Down) name = "Down";
        else if (k === Qt.Key_Print) name = "Print";
        else if (k === Qt.Key_Delete) name = "Delete";
        else if (ev.text && ev.text.trim().length === 1) name = ev.text.trim().toUpperCase();
        if (!name) return "";
        parts.push(name);
        return parts.join("+");
    }
    // untranslated: to here

    function assignShortcut(target, combo, force) {
        root.app.be.call("shortcuts", "change", {
            component: target.component,
            action: target.action,
            keys: combo,
            force: !!force
        }, function(r) {
            if (r.ok) {
                root.app.be.loadArea("shortcuts", true);
                root.app.addRecent("shortcuts", "list", qsTr("Shortcut “%1” changed").arg(target.label));
                root.app.toast.show(qsTr("Shortcut saved: %1").arg(combo || qsTr("none", "shortcut")));
            } else if (r.code === "busy" && r.owner) {
                root.app.ask.confirm(
                    qsTr("Shortcut in use"),
                    qsTr("“%1” is already used by “%2”. Reassign it to “%3”?").arg(combo).arg(r.owner.label).arg(target.label),
                    function() { root.assignShortcut(target, combo, true); },
                    qsTr("REASSIGN")
                );
            } else if (r.error) {
                root.app.toast.show(r.error, true);
            }
        });
    }

    function prettyKeyToken(tok) {
        var t = String(tok || "").trim();
        var map = {};
        // untranslated: from here
        map["Meta"] = "Super";
        map["Ctrl"] = "Ctrl";
        map["Alt"] = "Alt";
        // untranslated: to here
        map["Shift"] = qsTr("Shift"); // untranslated
        map["Print"] = qsTr("PrtSc"); // untranslated
        map["Del"] = qsTr("Del"); // untranslated
        map["Delete"] = qsTr("Del"); // untranslated
        map["Space"] = qsTr("Space"); // untranslated
        map["Return"] = qsTr("Enter"); // untranslated
        map["Enter"] = qsTr("Enter"); // untranslated
        map["PgUp"] = qsTr("PgUp"); // untranslated
        map["PgDown"] = qsTr("PgDn"); // untranslated
        map["Backtab"] = qsTr("Shift+Tab"); // untranslated
        map["Volume Up"] = qsTr("Volume +"); // untranslated
        map["Volume Down"] = qsTr("Volume −"); // untranslated
        map["Volume Mute"] = qsTr("Mute volume"); // untranslated
        map["Monitor Brightness Up"] = qsTr("Brightness +"); // untranslated
        map["Monitor Brightness Down"] = qsTr("Brightness −"); // untranslated
        map["Media Next"] = qsTr("Next"); // untranslated
        map["Media Previous"] = qsTr("Previous"); // untranslated
        map["Media Play"] = qsTr("Play"); // untranslated
        map["Media Pause"] = qsTr("Pause", "noun"); // untranslated
        map["Microphone Mute"] = qsTr("Mute mic"); // untranslated
        return map[t] || t;
    }

    function prettyKeyParts(keysStr) {
        var first = String(keysStr || "").split(",")[0].trim();
        if (!first) return [];
        return first.split("+").map(function(p) { return root.prettyKeyToken(p); }).filter(function(p) { return p !== ""; });
    }

    PageHeader {
        app: root.app
        slim: root.slim
        title: root.isInput ? qsTr("Mouse, touchpad & keyboard") : qsTr("Keyboard shortcuts")
        resettable: true
        modifiedCount: root.app ? root.app.be.modifiedList(root.isInput ? "input" : "shortcuts").length : 0
        extra: [
            RoundButton {
                visible: !root.isInput
                size: 34; soft: true; on: root.listeningFilter; icon: "keyboard"
                label: root.slim ? "" : (root.listeningFilter ? qsTr("Press a key…") : qsTr("By key"))
                onClicked: {
                    root.editingShortcut = null;
                    root.listeningFilter = !root.listeningFilter;
                    root.app.capturingShortcut = root.listeningFilter;
                    if (root.listeningFilter) keyCapture.forceActiveFocus();
                }
            },
            RoundButton {
                visible: !root.isInput
                size: 34; filled: true; icon: "plus"
                label: root.slim ? "" : qsTr("New shortcut")
                onClicked: root.app.openCustomShortcut()
            }
        ]
    }

    // ==================== PAGE 9: INPUT (Pairs) ====================
    Pairs {
        visible: root.isInput
        width: parent.width

        // Fila 1 izquierda: Teclado e idiomas
        ASection {
            app: root.app; anchorId: "keyboard"
            title: qsTr("Keyboard & layouts")
            tools: [
                RoundButton {
                    id: addLayoutBtn
                    size: 28; soft: true; icon: "plus"; label: qsTr("Add")
                    onClicked: {
                        var cur = root.kb.layouts || ["es"];
                        var vars = root.kb.variants || [""];
                        var avail = root.kb.available || [
                            { code: "es", name: "Español" },
                            { code: "latam", name: "Español (Latinoamérica)" },
                            { code: "us", name: "English (US)" },
                            { code: "gb", name: "Inglés (Reino Unido)" },
                            { code: "fr", name: "Francés" },
                            { code: "de", name: "Alemán" },
                            { code: "pt", name: "Portugués" }
                        ];
                        // The engine calls it id; the whole list, by name: the menu scrolls
                        var code = function(a) { return a.id || a.code; }, name = function(a) { return a.name || code(a); };
                        var items = avail.filter(function(a) { return cur.indexOf(code(a)) < 0; })
                            .sort(function(a, b) { return name(a).localeCompare(name(b)); }).map(function(a) {
                            return {
                                label: qsTr("%1 (%2)").arg(name(a)).arg(code(a)),
                                fn: function() {
                                    var nl = cur.slice(); nl.push(code(a));
                                    var nv = vars.slice(); nv.push("");
                                    root.applyLayouts(nl, nv, qsTr("Layout added: %1").arg(name(a)));
                                }
                            };
                        });
                        if (items.length) root.app.openPick(addLayoutBtn, items, true);
                    }
                }
            ]

            Repeater {
                model: root.kb.layouts || ["es"]
                delegate: FieldRow {
                    required property var modelData
                    required property int index
                    readonly property var all: root.kb.layouts || ["es"]
                    readonly property var allVars: root.kb.variants || [""]
                    text: index === 0 ? qsTr("%1 (primary)").arg(root.layoutName(modelData)) : root.layoutName(modelData)
                    value: String(modelData).toUpperCase()
                    RoundButton {
                        visible: index > 0
                        size: 28; soft: true; icon: "up"; tip: qsTr("Move up")
                        onClicked: {
                            var nl = all.slice(); var nv = allVars.slice();
                            var tl = nl[index - 1]; nl[index - 1] = nl[index]; nl[index] = tl;
                            var tv = nv[index - 1] || ""; nv[index - 1] = nv[index] || ""; nv[index] = tv;
                            root.applyLayouts(nl, nv, qsTr("Keyboard layout order updated"));
                        }
                    }
                    RoundButton {
                        visible: all.length > 1
                        size: 28; danger: true; icon: "trash"; tip: qsTr("Remove")
                        onClicked: {
                            var nl = all.slice(); var nv = allVars.slice();
                            nl.splice(index, 1); nv.splice(index, 1);
                            root.applyLayouts(nl, nv, qsTr("Keyboard layout removed"));
                        }
                    }
                }
            }

            FieldRow {
                below: TextField {
                    width: parent.width
                    hint: qsTr("Type here to test your keyboard layout…")
                    icon: "keyboard"
                }
            }

            FieldRow {
                text: qsTr("Repeat rate")
                value: root.repeatLabel(root.kb.repeatRate)
                Vessel {
                    width: 140
                    value: Math.max(0, Math.min(1, ((Number(root.kb.repeatRate) || 25) - 10) / 50))
                    live: false
                    onMoved: v => {
                        var r = Math.round(10 + v * 50);
                        root.app.applyChange("input", "apply", { keyboard: { repeatRate: r } }, null, qsTr("Repeat rate: %1 / s").arg(r));
                    }
                }
            }

            FieldRow {
                text: qsTr("Repeat delay")
                value: qsTr("%1 ms").arg(root.kb.repeatDelay || 600)
                Vessel {
                    width: 140
                    value: Math.max(0, Math.min(1, ((Number(root.kb.repeatDelay) || 600) - 150) / 850))
                    live: false
                    onMoved: v => {
                        var d = Math.round((150 + v * 850) / 25) * 25;
                        root.app.applyChange("input", "apply", { keyboard: { repeatDelay: d } }, null, qsTr("Delay: %1 ms").arg(d));
                    }
                }
            }

            FieldRow {
                text: qsTr("Num Lock")
                Segments {
                    even: true; pad: 8
                    options: [
                        { id: "keep", label: qsTr("Remember") },
                        { id: "on", label: qsTr("Yes") },
                        { id: "off", label: qsTr("No") }
                    ]
                    current: root.kb.numLock || "keep"
                    onPicked: id => root.app.applyChange("input", "apply", { keyboard: { numLock: id } }, null, qsTr("Num Lock updated"))
                }
            }

            PickRow {
                width: parent.width
                icon: "keyboard"
                text: qsTr("Compose key")
                value: root.composeLabel(root.kb.composeKey || "")
                onOpened: from => root.app.openPick(from, [
                    { label: qsTr("Disabled", "compose key"), on: !root.kb.composeKey, fn: function() { root.app.applyChange("input", "apply", { keyboard: { composeKey: "" } }, null, qsTr("Compose key disabled")); } },
                    { label: qsTr("Right Alt"), on: root.kb.composeKey === "compose:ralt", fn: function() { root.app.applyChange("input", "apply", { keyboard: { composeKey: "compose:ralt" } }, null, qsTr("Compose key: Right Alt")); } },
                    { label: qsTr("Menu key"), on: root.kb.composeKey === "compose:menu", fn: function() { root.app.applyChange("input", "apply", { keyboard: { composeKey: "compose:menu" } }, null, qsTr("Compose key: Menu")); } },
                    { label: qsTr("Caps Lock"), on: root.kb.composeKey === "compose:caps", fn: function() { root.app.applyChange("input", "apply", { keyboard: { composeKey: "compose:caps" } }, null, qsTr("Compose key: Caps Lock")); } },
                    { label: qsTr("Right Ctrl"), on: root.kb.composeKey === "compose:rctrl", fn: function() { root.app.applyChange("input", "apply", { keyboard: { composeKey: "compose:rctrl" } }, null, qsTr("Compose key: Right Ctrl")); } }
                ])
            }
        }

        // Row 1 right: Mouse
        ASection {
            app: root.app; anchorId: "mouse"
            title: qsTr("Mouse")
            FieldRow {
                text: qsTr("Pointer speed")
                value: root.speedLabel(root.ms.speed)
                Vessel {
                    width: 140; center: true
                    value: Math.max(-1, Math.min(1, Number(root.ms.speed) || 0))
                    live: false
                    onMoved: v => root.app.applyChange("input", "apply", { mouse: { speed: Math.round(v * 20) / 20 } }, null, qsTr("Mouse speed updated"))
                    onReset: root.app.applyChange("input", "apply", { mouse: { speed: 0.0 } }, null, qsTr("Normal speed"))
                }
            }
            Toggle {
                width: parent.width
                text: qsTr("Flat acceleration")
                hint: qsTr("No pointer acceleration; recommended for gaming")
                on: !!root.ms.flat
                onToggled: root.app.applyChange("input", "apply", { mouse: { flat: !root.ms.flat } }, null, qsTr("Acceleration updated"))
            }
            Toggle {
                width: parent.width
                text: qsTr("Primary button on the right")
                hint: qsTr("Left-handed mode")
                on: !!root.ms.leftHanded
                onToggled: root.app.applyChange("input", "apply", { mouse: { leftHanded: !root.ms.leftHanded } }, null, qsTr("Mouse buttons updated"))
            }
            Toggle {
                width: parent.width
                text: qsTr("Natural scrolling")
                hint: qsTr("Reverses scroll wheel direction")
                on: !!root.ms.naturalScroll
                onToggled: root.app.applyChange("input", "apply", { mouse: { naturalScroll: !root.ms.naturalScroll } }, null, qsTr("Scroll wheel updated"))
            }
        }

        // Row 2 (only if the computer has a touchpad or tablet/touchscreen)
        ASection {
            visible: !!root.tp.present
            app: root.app; anchorId: "touchpad"
            title: qsTr("Touchpad")
            FieldRow {
                text: qsTr("Speed")
                value: root.speedLabel(root.tp.speed)
                Vessel {
                    width: 140; center: true
                    value: Math.max(-1, Math.min(1, Number(root.tp.speed) || 0))
                    live: false
                    onMoved: v => root.app.applyChange("input", "apply", { touchpad: { speed: Math.round(v * 20) / 20 } }, null, qsTr("Touchpad speed updated"))
                }
            }
            Toggle { width: parent.width; text: qsTr("Tap to click"); on: root.tp.tapToClick !== false; onToggled: root.app.applyChange("input", "apply", { touchpad: { tapToClick: root.tp.tapToClick === false } }, null, qsTr("Tap to click updated")) }
            Toggle { width: parent.width; text: qsTr("Disable while typing"); on: root.tp.disableWhileTyping !== false; onToggled: root.app.applyChange("input", "apply", { touchpad: { disableWhileTyping: root.tp.disableWhileTyping === false } }, null, qsTr("Disable touchpad while typing updated")) }
            Toggle { width: parent.width; text: qsTr("Natural scrolling"); on: root.tp.naturalScroll !== false; onToggled: root.app.applyChange("input", "apply", { touchpad: { naturalScroll: root.tp.naturalScroll === false } }, null, qsTr("Touchpad scrolling updated")) }
        }

        ASection {
            visible: !!root.ts.present || !!root.tb.present
            app: root.app; anchorId: "touch"
            title: qsTr("Touchscreen & tablet")
            Toggle { visible: !!root.ts.present; width: parent.width; text: qsTr("Touchscreen enabled"); on: root.ts.enabled !== false; onToggled: root.app.applyChange("input", "apply", { touchscreen: { enabled: root.ts.enabled === false } }, null, qsTr("Touchscreen updated")) }
            Toggle { visible: !!root.tb.present; width: parent.width; text: qsTr("Left-handed tablet mode"); on: !!root.tb.leftHanded; onToggled: root.app.applyChange("input", "apply", { tablet: { leftHanded: !root.tb.leftHanded } }, null, qsTr("Tablet updated")) }
        }
    }

    // ==================== PAGE 10: KEYBOARD SHORTCUTS (Pairs) ====================
    Column {
        visible: !root.isInput
        width: parent.width
        spacing: 24

        Item {
            id: keyCapture
            focus: root.listeningFilter || !!root.editingShortcut
            Keys.onPressed: ev => {
                if (!root.listeningFilter && !root.editingShortcut) return;
                ev.accepted = true;
                if (ev.key === Qt.Key_Escape) {
                    root.listeningFilter = false;
                    root.editingShortcut = null;
                    root.app.capturingShortcut = false;
                    root.app.refocus();
                    return;
                }
                var combo = root.keyEventToCombo(ev);
                if (!combo) return;
                if (root.listeningFilter) {
                    scFilterField.text = combo;
                    root.listeningFilter = false;
                    root.app.capturingShortcut = false;
                } else if (root.editingShortcut) {
                    var target = root.editingShortcut;
                    root.editingShortcut = null;
                    root.app.capturingShortcut = false;
                    root.assignShortcut(target, combo, false);
                }
            }
        }

        TextField {
            id: scFilterField
            width: parent.width
            hint: qsTr("Filter shortcuts by action or keys…")
            icon: "search"
            onTextChanged: root.shortcutFilter = text
        }

        Pairs {
            width: parent.width

            Repeater {
                model: root.at.groups || []
                delegate: ASection {
                    required property var modelData
                    readonly property var filtered: {
                        var q = root.shortcutFilter.trim().toLowerCase();
                        var items = modelData.items || [];
                        if (!q) return items;
                        return items.filter(function(it) {
                            return (it.label || "").toLowerCase().indexOf(q) >= 0 || (it.keys || "").toLowerCase().indexOf(q) >= 0;
                        });
                    }
                    visible: filtered.length > 0
                    whole: true
                    title: modelData.name || modelData.label || qsTr("Shortcuts")
                    count: String(filtered.length)
                    Repeater {
                        model: filtered
                        delegate: FieldRow {
                            required property var modelData
                            readonly property bool editing: !!root.editingShortcut && root.editingShortcut.action === modelData.action && root.editingShortcut.component === modelData.component
                            readonly property var keyParts: root.prettyKeyParts(modelData.keys)
                            text: modelData.label || modelData.action
                            Item {
                                implicitWidth: editing ? editChip.implicitWidth : (keyParts.length > 0 ? capRow.implicitWidth : emptyChip.implicitWidth)
                                implicitHeight: 28
                                width: implicitWidth; height: implicitHeight
                                Row {
                                    id: capRow
                                    visible: !editing && keyParts.length > 0
                                    anchors.verticalCenter: parent.verticalCenter
                                    spacing: 4
                                    Repeater {
                                        model: keyParts
                                        delegate: Rectangle {
                                            required property string modelData
                                            height: 26; width: kLbl.implicitWidth + 14; radius: Theme.r(7)
                                            color: Theme.creamA(0.09)
                                            border.width: 1; border.color: Theme.creamA(0.18)
                                            Say { id: kLbl; anchors.centerIn: parent; size: 11.5; strong: 600; text: modelData }
                                        }
                                    }
                                }
                                Rectangle {
                                    id: editChip
                                    visible: editing
                                    anchors.verticalCenter: parent.verticalCenter
                                    height: 26; implicitWidth: editLbl.implicitWidth + 16; width: implicitWidth; radius: Theme.r(7)
                                    color: Theme.fade(Theme.red, Theme.dark ? 0.28 : 0.16)
                                    border.width: 1; border.color: Theme.red
                                    Say { id: editLbl; anchors.centerIn: parent; size: 11.5; strong: 600; color: Theme.accentText; text: qsTr("Press keys…") }
                                }
                                Rectangle {
                                    id: emptyChip
                                    visible: !editing && keyParts.length === 0
                                    anchors.verticalCenter: parent.verticalCenter
                                    height: 26; implicitWidth: emptyLbl.implicitWidth + 16; width: implicitWidth; radius: Theme.r(7)
                                    color: Theme.creamA(0.05)
                                    Say { id: emptyLbl; anchors.centerIn: parent; quiet: true; size: 11.5; text: qsTr("Unassigned") }
                                }
                                MouseArea {
                                    anchors.fill: parent; cursorShape: Qt.PointingHandCursor
                                    onClicked: {
                                        root.listeningFilter = false;
                                        root.editingShortcut = editing ? null : modelData;
                                        root.app.capturingShortcut = !!root.editingShortcut;
                                        if (root.editingShortcut) keyCapture.forceActiveFocus();
                                    }
                                }
                            }
                            RoundButton {
                                visible: !!modelData.keys
                                size: 28; icon: "close"; tip: qsTr("Clear shortcut")
                                onClicked: root.assignShortcut(modelData, "", true)
                            }
                            RoundButton {
                                visible: !!modelData.custom
                                size: 28; danger: true; icon: "trash"; tip: qsTr("Delete custom shortcut")
                                onClicked: root.app.applyChange("shortcuts", "delete", { action: modelData.action }, null, qsTr("Custom shortcut deleted"))
                            }
                        }
                    }
                }
            }
        }
    }
}
