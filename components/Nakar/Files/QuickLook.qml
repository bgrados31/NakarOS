import QtQuick
import QtMultimedia
import Nakar.Parts

// Quick look (Space): the selected file enlarged without opening another app. Photos, videos, and audio play;
// for the rest, the first page, start of text, or contents. ← → next, Enter opens it, Space or Esc closes. Each face supplies the header.
Item {
    id: ql
    required property var app
    property var entry: null
    property var peek: null                  // what `nakar files peek` returns
    readonly property var info: peek || ({ items: [], count: 0 })
    readonly property bool shown: !!entry
    property string path: ""                 // the actual file: itself, or its copy if the app has to extract it first (`fetch`)
    readonly property string url: Format.url(path)
    readonly property string suffix: entry ? entry.suffix : ""
    readonly property string cat: entry ? entry.cat : ""
    readonly property bool media: cat === "image" || cat === "video" || cat === "audio"
    readonly property bool small: width < 560
    readonly property color tint: Kinds.tint(cat, suffix)
    readonly property string detail: !entry ? "" : [entry.isDir ? "" : Format.human(entry.size), peek && peek.pages ? Format.plural(peek.pages, qsTr("page"), qsTr("pages")) : "", qsTr("%1 of %2").arg(entry.fi + 1).arg(app.sel.flat.length)].filter(x => x).join("  ·  ")
    readonly property bool canBack: shown && entry.fi > 0
    readonly property bool canNext: shown && entry.fi < app.sel.flat.length - 1
    default property alias head: over.data   // header, provided by each face
    property real headroom: 64                    // its size
    property real gap: 28
    property color ground: Theme.navA(0.95)
    anchors.fill: parent
    z: 5
    visible: shown

    function show(e) {
        entry = e; peek = null; path = "";
        const got = p => {
            if (entry !== e) return;
            if (!p) return close();
            path = p;
            if (!media) app.engine.run(["peek", p, e.cat], r => { if (ql.entry === e) ql.peek = r; });
        };
        if (app.fetch && !e.isDir) app.fetch(e, got); else got(e.path);
    }
    function close() { entry = null; peek = null; path = ""; }
    function toggle() {
        if (shown) return close();
        const e = app.sel.has(app.sel.focusPath) ? app.sel.byPath[app.sel.focusPath] : app.sel.entries[0];
        if (e) show(e);
    }
    function step(d) {
        const e = app.sel.flat[entry.fi + d];
        if (!e) return;
        app.sel.only(e.path); app.page.ensure(e.path);
        show(e);
    }
    function open() { const e = entry; close(); app.openEntry(e); }
    // the folder changed: follows its file, or closes if it is gone
    function follow() { if (!shown) return; const e = app.sel.byPath[entry.path]; if (e) entry = e; else close(); }

    Rectangle { anchors.fill: parent; color: ql.ground }
    MouseArea { anchors.fill: parent; acceptedButtons: Qt.AllButtons; hoverEnabled: true; onClicked: ql.close(); onWheel: w => w.accepted = true }

    Item {
        anchors.left: parent.left; anchors.right: parent.right; anchors.top: parent.top; anchors.bottom: parent.bottom; anchors.margins: ql.small ? 10 : 28; anchors.topMargin: ql.headroom + (ql.small ? 10 : ql.gap)
        Loader {
            id: body
            anchors.fill: parent
            // another file, another body: whatever was playing stops
            readonly property string key: ql.entry ? ql.path + "|" + (ql.peek ? 1 : 0) : ""
            onKeyChanged: Qt.callLater(renew)
            function renew() { active = false; active = ql.shown; }
            active: false
            sourceComponent: !ql.path ? waiting : ql.cat === "image" ? picture : ql.cat === "video" ? film : ql.cat === "audio" ? sound
                           : !ql.peek ? waiting : !ql.peek.ok ? nothing : ({ pdf: page, text: words, archive: inside, dir: folder })[ql.peek.kind] || nothing
        }
    }

    component Say: Column {
        property string icon: "file"
        property string title: ""
        property string line: ""
        anchors.centerIn: parent; width: parent.width; spacing: 10
        VIcon { anchors.horizontalCenter: parent.horizontalCenter; name: parent.icon; size: Math.min(96, ql.height / 6); color: ql.tint }
        Title { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: Theme.phrase(parent.title); size: ql.small ? 26 : 34; color: Theme.cream }
        Text { visible: text !== ""; width: parent.width; horizontalAlignment: Text.AlignHCenter; wrapMode: Text.Wrap; text: parent.line; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 14 }
    }
    // a single click on the file does not close; a double click opens it
    component Hit: MouseArea { onDoubleClicked: ql.open() }
    component Still: Image {
        id: still
        anchors.fill: parent; fillMode: Image.PreserveAspectFit; asynchronous: true; autoTransform: true
        sourceSize: Qt.size(Math.min(4096, width * 2), Math.min(4096, height * 2))
        Hit { x: (still.width - still.paintedWidth) / 2; y: (still.height - still.paintedHeight) / 2; width: still.paintedWidth; height: still.paintedHeight }
    }
    Component {
        id: picture
        Item {
            readonly property bool moving: /^(gif|webp)$/.test(ql.suffix)
            AnimatedImage {
                id: anim
                visible: parent.moving; anchors.fill: parent; fillMode: Image.PreserveAspectFit; source: parent.moving ? ql.url : ""
                Hit { x: (anim.width - anim.paintedWidth) / 2; y: (anim.height - anim.paintedHeight) / 2; width: anim.paintedWidth; height: anim.paintedHeight }
            }
            Still { id: photo; visible: !parent.moving; source: parent.moving ? "" : ql.url }
            Say { visible: (parent.moving ? anim.status : photo.status) === Image.Error; icon: "image"; title: qsTr("Can't display"); line: qsTr("It's damaged or its format isn't supported") }
        }
    }
    Component { id: page; Item { Still { source: ql.info.image ? Format.url(ql.info.image) : "" } } }
    Component {
        id: film
        Item {
            MediaPlayer { id: player; source: ql.url; audioOutput: AudioOutput { volume: 0.8 } videoOutput: out; loops: MediaPlayer.Infinite; Component.onCompleted: play() }
            VideoOutput { id: out; anchors.fill: parent; anchors.bottomMargin: 20 }
            Hit { x: out.contentRect.x; y: out.contentRect.y; width: out.contentRect.width; height: out.contentRect.height; onClicked: player.playing ? player.pause() : player.play() }
            SeekBar { anchors.bottom: parent.bottom; anchors.horizontalCenter: parent.horizontalCenter; width: Math.max(120, out.contentRect.width); height: 16; value: player.duration > 0 ? player.position / player.duration : 0; onMoved: v => player.position = v * player.duration }
            Say { visible: player.error !== MediaPlayer.NoError; icon: "video"; title: qsTr("CAN'T PLAY"); line: player.errorString }
        }
    }
    Component {
        id: sound
        Item {
            MediaPlayer { id: tune; source: ql.url; audioOutput: AudioOutput { volume: 0.8 } Component.onCompleted: play() }
            Column {
                anchors.centerIn: parent; width: Math.min(parent.width, 520); spacing: 12
                Diamond { anchors.horizontalCenter: parent.horizontalCenter; size: Math.min(110, ql.height / 4); big: true; icon: tune.playing ? "pause" : "play"; onClicked: tune.playing ? tune.pause() : tune.play() }
                Title { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: tune.metaData.stringValue(MediaMetaData.Title) || Format.stem(ql.entry ? ql.entry.name : ""); size: ql.small ? 26 : 34; color: Theme.cream }
                Text { visible: text !== ""; width: parent.width; horizontalAlignment: Text.AlignHCenter; elide: Text.ElideRight; text: tune.metaData.stringValue(MediaMetaData.ContributingArtist) || tune.metaData.stringValue(MediaMetaData.AlbumArtist) || ""; color: Theme.muted; font.family: Theme.ui; font.pixelSize: 14 }
                SeekBar { width: parent.width; height: 18; handle: true; value: tune.duration > 0 ? tune.position / tune.duration : 0; onMoved: v => tune.position = v * tune.duration }
                Text { width: parent.width; horizontalAlignment: Text.AlignHCenter; text: tune.error !== MediaPlayer.NoError ? qsTr("Can't play") : Format.clock(tune.position) + "  /  " + Format.clock(tune.duration); color: Theme.muted; font.family: Theme.cond; font.pixelSize: 13 }
            }
        }
    }
    Component {
        id: words
        Rectangle {
            color: Theme.ink; radius: Theme.radius; border.width: 1; border.color: Theme.creamA(0.1)
            Hit { anchors.fill: parent }
            Flickable {
                id: sheet
                anchors.fill: parent; anchors.margins: 1
                clip: true; contentHeight: text.height + 24; boundsBehavior: Flickable.StopAtBounds
                Text { id: text; x: 16; y: 12; width: sheet.width - 32; text: ql.info.text ? ql.info.text + (ql.info.truncated ? "\n…" : "") : qsTr("(empty)"); textFormat: Text.PlainText; wrapMode: Text.WrapAnywhere; color: Theme.creamA(ql.info.text ? 0.9 : 0.5); font.family: "monospace"; font.pixelSize: 13 }
            }
            ScrollBar { target: sheet; anchors.right: parent.right; height: parent.height }
        }
    }
    Component {
        id: inside
        Item {
            Say { visible: !!ql.info.locked; icon: "lock"; title: qsTr("PASSWORD PROTECTED"); line: qsTr("You'll be asked for it when extracting") }
            Hit { anchors.fill: parent }
            Column {
                visible: !ql.info.locked
                anchors.horizontalCenter: parent.horizontalCenter; width: Math.min(parent.width, 760); height: parent.height; spacing: 8
                Text { id: count; text: ql.info.count > ql.info.items.length ? qsTr("%1  ·  first %2").arg(Format.plural(ql.info.count, qsTr("item"), qsTr("items"))).arg(ql.info.items.length) : Format.plural(ql.info.count, qsTr("item"), qsTr("items")); color: ql.tint; font.family: Theme.cond; font.weight: Font.DemiBold; font.pixelSize: 14 }
                ListView {
                    width: parent.width; height: parent.height - count.height - 8
                    clip: true; boundsBehavior: Flickable.StopAtBounds; model: ql.info.items
                    delegate: Item {
                        id: item
                        required property string modelData
                        required property int index
                        readonly property string kind: modelData.endsWith("/") ? "dir" : Kinds.of(Format.ext(modelData))
                        width: ListView.view.width; height: 30
                        Rectangle { anchors.fill: parent; color: Theme.creamA(item.index % 2 ? 0 : 0.04) }
                        VIcon { x: 10; anchors.verticalCenter: parent.verticalCenter; name: Kinds.glyph(item.kind); size: 15; color: Kinds.tint(item.kind, Format.ext(item.modelData)) }
                        Text { x: 36; width: parent.width - 46; anchors.verticalCenter: parent.verticalCenter; text: item.modelData; elide: Text.ElideMiddle; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 14 }
                    }
                }
            }
        }
    }
    Component { id: folder; Item { Hit { anchors.fill: parent } Say { icon: "folderFill"; title: ql.info.count ? Format.plural(ql.info.count, qsTr("ITEM"), qsTr("ITEMS")) : qsTr("Empty folder"); line: ql.info.hidden ? qsTr("%1  ·  Enter to open").arg(Format.plural(ql.info.hidden, qsTr("hidden"), qsTr("hidden", "plural"))) : qsTr("Press Enter to open") } } }
    Component { id: waiting; Item { Say { icon: ql.entry ? ql.entry.icon : "file"; title: qsTr("LOADING…") } } }
    Component { id: nothing; Item { Hit { anchors.fill: parent } Say { icon: ql.entry ? ql.entry.icon : "file"; title: ql.peek && !ql.info.ok ? qsTr("Can't read file") : qsTr("No preview"); line: ql.peek && !ql.info.ok ? ql.info.msg : qsTr("Press Enter to open with its app") } } }
    Item { id: over; anchors.fill: parent }
}
