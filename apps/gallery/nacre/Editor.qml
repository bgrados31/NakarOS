import QtQuick
import Quickshell.Io
import Nakar.Parts
import Nakar.Nacre

// In-place photo editor: light, color, filters, crop, and straighten. Live preview; original is untouched until saved,
// when the previous version goes to trash or a copy is saved separately.
Item {
    id: ed
    required property var win
    property Item behind: null
    property bool open: false
    property string path: ""
    property string tab: "lighting"
    property var e: ({})
    property var past: []
    property var next: []
    property bool compare: false
    property string error: ""
    readonly property alias leave: leave
    readonly property bool busy: saver.running
    readonly property bool dirty: JSON.stringify(clean(e)) !== "{}"
    readonly property bool side: width >= 760
    readonly property var crop: e.crop || [0, 0, 1, 1]
    signal closed()
    signal saved(string path, bool copy)
    anchors.fill: parent
    visible: open

    readonly property var light: [["light", qsTr("Light", "photo"), "sun"], ["contrast", qsTr("Contrast"), "contrast"], ["high", qsTr("Highlights"), "sliders"], ["shade", qsTr("Shadows"), "moon"], ["vig", qsTr("Vignette"), "vignette"]]
    readonly property var color: [["sat", qsTr("Saturation"), "drop"], ["warm", qsTr("Warmth"), "sun"], ["tint", qsTr("Tint"), "filters"], ["fade", qsTr("Fade"), "eye"]]
    readonly property var filters: [
        {name: qsTr("Original"), v: {}},
        {name: qsTr("Tide"), v: {warm: -0.25, shade: 0.35, sat: 0.12, contrast: 0.1}},
        {name: qsTr("Coral"), v: {warm: 0.4, light: 0.08, sat: 0.18, fade: 0.12}},
        {name: qsTr("Nacre"), v: {fade: 0.45, high: 0.2, sat: -0.18, tint: 0.2}},
        {name: qsTr("Abyss"), v: {contrast: 0.45, shade: -0.35, sat: -0.1, warm: -0.15, vig: 0.35}},
        {name: qsTr("Summer"), v: {light: 0.16, warm: 0.25, sat: 0.35, contrast: 0.12}},
        {name: qsTr("Rain"), v: {warm: -0.4, sat: -0.35, fade: 0.2, contrast: 0.08}},
        {name: qsTr("Film"), v: {fade: 0.3, contrast: 0.22, warm: 0.15, vig: 0.25, high: -0.2}},
        {name: qsTr("Ink"), v: {sat: -1, contrast: 0.3}},
        {name: qsTr("Silver"), v: {sat: -1, fade: 0.35, light: 0.08}}
    ]
    readonly property var colorKeys: ["light", "contrast", "high", "shade", "sat", "warm", "tint", "fade", "vig"]

    function start(p) { path = p; e = {}; past = []; next = []; error = ""; tab = "lighting"; ratio = 0; open = true; }
    function close() { if (busy) return; open = false; closed(); }
    function askClose() { if (dirty) leave.confirm(qsTr("Discard changes"), qsTr("The photo will stay as it was."), () => ed.close(), qsTr("Discard")); else close(); }
    // no-op changes are not saved
    function clean(v) {
        const o = {};
        for (const k in v) { const x = v[k]; if (k === "crop" ? x && (x[0] > 0.0005 || x[1] > 0.0005 || x[2] < 0.9995 || x[3] < 0.9995) : x) o[k] = x; }
        return o;
    }
    // a whole gesture is one undo step: `mark` before starting
    function mark() { past = past.concat([JSON.stringify(e)]).slice(-60); next = []; }
    function set(patch) { e = Object.assign({}, e, patch); }
    function step(patch) { mark(); set(patch); }
    function undo() { if (!past.length) return; next = next.concat([JSON.stringify(e)]); e = JSON.parse(past[past.length - 1]); past = past.slice(0, -1); }
    function redo() { if (!next.length) return; past = past.concat([JSON.stringify(e)]); e = JSON.parse(next[next.length - 1]); next = next.slice(0, -1); }
    function filter(v) { const p = {}; for (const k of colorKeys) p[k] = v[k] || 0; step(p); }
    function turn(d) {
        // crop rotates with the photo
        const c = crop, k = d > 0 ? [1 - c[1] - c[3], c[0], c[3], c[2]] : [c[1], 1 - c[0] - c[2], c[3], c[2]];
        const flip = !!e.fh !== !!e.fv ? -d : d;         // when flipped, rotating right rotates left internally
        step({turn: (((e.turn || 0) + flip) % 4 + 4) % 4, crop: k, angle: e.angle || 0});
        if (ratio) fitRatio();
    }
    function mirror(v) { const c = crop; step(Object.assign({angle: -(e.angle || 0)}, v ? {fv: !e.fv, crop: [c[0], 1 - c[1] - c[3], c[2], c[3]]} : {fh: !e.fh, crop: [1 - c[0] - c[2], c[1], c[2], c[3]]})); }
    property real ratio: 0               // -1, the photo's original ratio
    readonly property real ratioNow: ratio < 0 ? canvasW / Math.max(1, canvasH) : ratio
    function fitRatio() {
        if (!ratio) return;
        const k = ratioNow * canvasH / canvasW, w = Math.min(1, k), h = w / k;
        set({crop: [(1 - w) / 2, (1 - h) / 2, w, h]});
    }
    function save(copy) {
        if (busy || !dirty) return;
        error = "";
        saver.copy = copy;
        saver.command = win.nakar("photo", "adjust", path, JSON.stringify(clean(e)), ...(copy ? ["--copy"] : []));
        saver.running = true;
    }
    Process {
        id: saver
        property bool copy
        property string out: ""
        stdout: StdioCollector { onStreamFinished: saver.out = text.trim() }
        onExited: code => Qt.callLater(() => {
            if (code !== 0 && code !== 5) { ed.error = code === 4 ? qsTr("Can't save in this folder. Try \"Save copy\".") : code === 6 ? qsTr("This image format can't be edited.") : qsTr("Couldn't save."); return; }
            ed.open = false;
            ed.saved(saver.out || ed.path, copy);
            ed.closed();
        })
    }
    function key(k, mods) {
        const ctrl = mods & Qt.ControlModifier;
        if (k === Qt.Key_Escape) askClose();
        else if (ctrl && k === Qt.Key_Z) mods & Qt.ShiftModifier ? redo() : undo();
        else if (ctrl && k === Qt.Key_Y) redo();
        else if (ctrl && k === Qt.Key_S) save(!!(mods & Qt.ShiftModifier));
        else if (k === Qt.Key_R) turn(mods & Qt.ShiftModifier ? -1 : 1);
        else if (k === Qt.Key_H) mirror(false);
        else if (k === Qt.Key_V) mirror(true);
        return true;
    }

    // ── the photo ──
    readonly property bool cropping: tab === "crop"
    readonly property bool turned: ((e.turn || 0) % 2) === 1
    readonly property real photoW: photo.implicitWidth || 1
    readonly property real photoH: photo.implicitHeight || 1
    readonly property real canvasW: turned ? photoH : photoW
    readonly property real canvasH: turned ? photoW : photoH
    Item {
        id: area
        x: Theme.rim; y: Theme.under
        width: (ed.side ? sheet.x : ed.width) - Theme.rim - x; height: (ed.side ? ed.height : sheet.y) - Theme.rim - y
        readonly property var c: ed.cropping ? [0, 0, 1, 1] : ed.crop
        readonly property real k: Math.min(width / (ed.canvasW * c[2]), height / (ed.canvasH * c[3]))
        Item {
            id: port
            anchors.centerIn: parent
            width: Math.round(ed.canvasW * area.c[2] * area.k); height: Math.round(ed.canvasH * area.c[3] * area.k)
            Item {
                id: scene
                anchors.fill: parent; clip: true
                Item {
                    id: canvas
                    width: ed.canvasW * area.k; height: ed.canvasH * area.k
                    x: -area.c[0] * width; y: -area.c[1] * height
                    clip: true
                    Item {
                        // straighten: rotate and zoom just enough to avoid empty corners
                        anchors.fill: parent
                        rotation: ed.e.angle || 0
                        scale: { const a = Math.abs(rotation) * Math.PI / 180; return Math.cos(a) + Math.sin(a) * Math.max(width / Math.max(1, height), height / Math.max(1, width)); }
                        Item {
                            anchors.fill: parent
                            transform: Scale { origin.x: canvas.width / 2; origin.y: canvas.height / 2; xScale: ed.e.fh ? -1 : 1; yScale: ed.e.fv ? -1 : 1 }
                            Image {
                                id: photo
                                anchors.centerIn: parent
                                width: ed.turned ? canvas.height : canvas.width; height: ed.turned ? canvas.width : canvas.height
                                rotation: (ed.e.turn || 0) * 90
                                source: ed.open ? ed.win.src(ed.path) : ""
                                sourceSize: Qt.size(2400, 2400); fillMode: Image.PreserveAspectFit
                                autoTransform: true; asynchronous: true; smooth: true; mipmap: true; cache: false
                            }
                        }
                    }
                }
            }
            ShaderEffectSource { id: seen; sourceItem: scene; hideSource: true; visible: false; anchors.fill: parent }
            Tuned {
                anchors.fill: parent
                photo: seen; e: ed.e; before: ed.compare ? 2 : 0
                cut: ed.cropping ? Qt.vector4d(ed.crop[0], ed.crop[1], ed.crop[2], ed.crop[3]) : Qt.vector4d(0, 0, 1, 1)
            }
            CropBox {
                visible: ed.cropping && photo.status === Image.Ready
                anchors.fill: parent
                box: ed.crop; ratio: ed.ratioNow
                property bool started: false
                onChanged: box => { if (!started) { ed.mark(); started = true; } ed.set({crop: box}); }
                onReleased: started = false
            }
        }
        MouseArea { enabled: !ed.cropping; anchors.fill: port; onPressed: ed.compare = true; onReleased: ed.compare = false; onCanceled: ed.compare = false; onWheel: w => w.accepted = true }
        Say { visible: ed.compare; x: port.x + 14; y: port.y + 12; text: qsTr("Before"); strong: 660; color: "#ffffff"; style: Text.Raised; styleColor: Qt.rgba(0, 0, 0, 0.5) }
        Say { visible: photo.status === Image.Error; anchors.centerIn: parent; text: qsTr("Can't open this image") }
    }

    // ── controls ──
    component Knob: Item {
        id: knob
        required property var modelData
        readonly property string k: modelData[0]
        readonly property bool half: k === "fade" || k === "vig"
        readonly property real v: ed.e[k] || 0
        width: parent ? parent.width : 0; height: 54
        VIcon { y: 4; name: knob.modelData[2]; size: 18; color: Math.abs(knob.v) > 0.001 ? Theme.accentText : Theme.muted }
        Say { x: 27; y: 3; text: knob.modelData[1]; strong: 580 }
        Say { anchors.right: parent.right; y: 3; quiet: true; size: 13; text: Math.round(knob.v * 100) }
        Vessel {
            y: 26; width: parent.width; center: !knob.half; value: knob.v
            property bool started: false
            onMoved: v => { if (!started) { ed.mark(); started = true; } const p = {}; p[knob.k] = v; ed.set(p); }
            onReleased: started = false
            onReset: { const p = {}; p[knob.k] = 0; ed.set(p); started = false; }
        }
    }
    Item {
        id: sheet
        objectName: ed.side ? "panel" : "wide"
        readonly property real m: Theme.rim
        x: ed.side ? ed.width - width - m : m
        y: ed.side ? Theme.under : ed.height - height - m
        width: ed.side ? Math.min(330, ed.width * 0.34) : ed.width - 2 * m
        height: ed.side ? ed.height - Theme.under - m : Math.min(280, ed.height * 0.45)
        MouseArea { anchors.fill: parent; onWheel: w => w.accepted = true }
        Glass { anchors.fill: parent; behind: ed.behind; radius: 26; tint: 0.8 }
        Segments {
            id: tabs
            anchors.horizontalCenter: parent.horizontalCenter; y: 12; pad: 12
            options: [{id: "lighting", label: qsTr("Light", "photo")}, {id: "color", label: qsTr("Color")}, {id: "filters", label: qsTr("Filters")}, {id: "crop", label: qsTr("Crop")}]
            current: ed.tab
            onPicked: id => ed.tab = id
        }
        Flickable {
            id: body
            x: 20; y: 62; width: parent.width - 40; height: feet.y - y - 10
            contentHeight: pages.implicitHeight; clip: true; boundsBehavior: Flickable.StopAtBounds
            Column {
                id: pages
                width: parent.width
                Column { visible: ed.tab === "lighting"; width: parent.width; spacing: 4; Repeater { model: ed.light; Knob {} } }
                Column { visible: ed.tab === "color"; width: parent.width; spacing: 4; Repeater { model: ed.color; Knob {} } }
                Grid {
                    id: looks
                    visible: ed.tab === "filters"
                    readonly property int n: Math.max(3, Math.floor(body.width / 96))
                    columns: n; spacing: 8
                    Image { id: mini; visible: false; source: photo.source; sourceSize: Qt.size(180, 180); asynchronous: true; autoTransform: true }
                    Repeater {
                        model: ed.filters
                        Item {
                            id: look
                            required property var modelData
                            readonly property bool on: ed.colorKeys.every(k => Math.abs((ed.e[k] || 0) - (modelData.v[k] || 0)) < 0.001)
                            width: (body.width - (looks.n - 1) * 8) / looks.n; height: width + 24
                            Item {
                                width: parent.width; height: width; clip: true
                                Tuned { anchors.centerIn: parent; readonly property real r: mini.implicitWidth / Math.max(1, mini.implicitHeight); width: r > 1 ? parent.width * r : parent.width; height: r > 1 ? parent.width : parent.width / Math.max(0.1, r); photo: mini; e: look.modelData.v }
                            }
                            Rectangle { width: parent.width; height: width; color: "transparent"; border.width: look.on ? 3 : 0; border.color: Theme.red }
                            Say { y: parent.width + 5; width: parent.width; horizontalAlignment: Text.AlignHCenter; size: 12; strong: look.on ? 680 : 520; text: look.modelData.name }
                            MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: ed.filter(look.modelData.v) }
                        }
                    }
                }
                Column {
                    visible: ed.tab === "crop"; width: parent.width; spacing: 14
                    Row {
                        spacing: 6
                        RoundButton { soft: true; size: 42; icon: "rotate"; tip: qsTr("Rotate left  ·  Shift+R"); onClicked: ed.turn(-1) }
                        RoundButton { soft: true; size: 42; icon: "turn"; tip: qsTr("Rotate right  ·  R"); onClicked: ed.turn(1) }
                        RoundButton { soft: true; size: 42; icon: "flip"; tip: qsTr("Flip horizontally  ·  H"); onClicked: ed.mirror(false) }
                        RoundButton { soft: true; size: 42; icon: "flip"; rotation: 90; tip: qsTr("Flip vertically  ·  V"); onClicked: ed.mirror(true) }
                    }
                    Item {
                        width: parent.width; height: 50
                        Say { text: qsTr("Straighten"); strong: 580 }
                        Say { anchors.right: parent.right; quiet: true; size: 13; text: (Math.round((ed.e.angle || 0) * 10) / 10).toString().replace(".", Qt.locale().decimalPoint) + "°" }
                        Vessel {
                            y: 24; width: parent.width; center: true; step: 0.0112; value: (ed.e.angle || 0) / 45
                            property bool started: false
                            onMoved: v => { if (!started) { ed.mark(); started = true; } ed.set({angle: Math.round(v * 450) / 10}); }
                            onReleased: started = false
                            onReset: ed.set({angle: 0})
                        }
                    }
                    Say { text: qsTr("Aspect ratio"); strong: 580 }
                    Flow {
                        width: parent.width; spacing: 6
                        Repeater {
                            model: [[qsTr("Free"), 0], [qsTr("Original"), -1], ["1:1", 1], ["4:3", 4 / 3], ["3:4", 3 / 4], ["16:9", 16 / 9], ["9:16", 9 / 16]]
                            RoundButton { required property var modelData; size: 34; soft: true; label: modelData[0]; on: ed.ratio === modelData[1]; onClicked: { ed.ratio = modelData[1]; if (ed.ratio) { ed.mark(); ed.fitRatio(); } } }
                        }
                    }
                }
            }
        }
        Column {
            id: feet
            x: 20; width: parent.width - 40; anchors.bottom: parent.bottom; anchors.bottomMargin: 20; spacing: 8
            Say { visible: text !== ""; width: parent.width; wrapMode: Text.Wrap; size: 13; color: Theme.danger; text: ed.error }
            Row {
                width: parent.width; spacing: 8
                TextButton { width: (parent.width - 8) * 0.5; text: qsTr("Save copy"); enabled: ed.dirty && !ed.busy; onClicked: ed.save(true) }
                TextButton { width: (parent.width - 8) * 0.5; text: ed.busy ? qsTr("Saving…") : qsTr("Save"); filled: true; enabled: ed.dirty && !ed.busy; onClicked: ed.save(false) }
            }
        }
    }
    Ask { id: leave; onClosed: ed.win.refocus() }
}
