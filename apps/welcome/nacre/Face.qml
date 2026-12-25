// Welcome in NakarOS: four short pages, each with a single decision.
import QtQuick
import Nakar.Parts
import Nakar.Nacre

Shell {
    id: face
    required property var app
    readonly property bool slim: width < 620
    readonly property var names: [qsTr("Look & feel"), qsTr("Background"), qsTr("Programs"), qsTr("Guide")]
    // The ones almost everyone installs on day one. `id` is the store's
    readonly property var programs: [
        { id: "com.discordapp.Discord", icon: "headset", name: "Discord", what: qsTr("Talk with your people") },
        { id: "com.valvesoftware.Steam", icon: "gamepad", name: "Steam", what: qsTr("Your games") },
        { id: "com.spotify.Client", icon: "music", name: "Spotify", what: qsTr("Music online") },
        { id: "com.rtosta.zapzap", icon: "phone", name: "WhatsApp", what: qsTr("It is called ZapZap") },
        { id: "org.libreoffice.LibreOffice", icon: "sheet", name: "LibreOffice", what: qsTr("Instead of Office") },
        { id: "org.kde.krita", icon: "brush", name: "Krita", what: qsTr("Draw and paint") },
        { id: "org.gimp.GIMP", icon: "wand", name: "GIMP", what: qsTr("Instead of Photoshop") },
        { id: "com.obsproject.Studio", icon: "camera", name: "OBS Studio", what: qsTr("Record and stream") },
        { id: "us.zoom.Zoom", icon: "people", name: "Zoom", what: qsTr("Classes and meetings") }
    ]

    // Top of each page: what is being decided and why
    component Head: Column {
        property string title: ""
        property string text: ""
        width: parent.width; spacing: 4; bottomPadding: 8
        Say { width: parent.width; wrapMode: Text.Wrap; title: true; size: face.slim ? 24 : 30; text: parent.title }
        Say { width: parent.width; wrapMode: Text.Wrap; quiet: true; size: 15; text: parent.text }
    }
    // A miniature desktop: its wallpaper, bar, window, and dock, in that mode's colors
    component Mini: Item {
        id: mini
        property var tones: ({})
        property string picture: ""
        RoundImage { anchors.fill: parent; radius: Theme.r(14); pixels: 640; seed: "nakar"; source: mini.picture }
        Rectangle { x: 10; y: 8; width: parent.width * 0.16; height: 9; radius: Theme.r(4.5); color: Qt.alpha(mini.tones.surface || "#888", 0.85) }
        Rectangle { x: parent.width - width - 10; y: 8; width: parent.width * 0.2; height: 9; radius: Theme.r(4.5); color: Qt.alpha(mini.tones.surface || "#888", 0.85) }
        Rectangle {
            anchors.centerIn: parent; anchors.verticalCenterOffset: -2
            width: parent.width * 0.56; height: parent.height * 0.5; radius: Theme.r(9); color: mini.tones.surface || "#888"
            Rectangle { x: 10; y: 10; width: parent.width * 0.4; height: 7; radius: Theme.r(3.5); color: mini.tones.text || "#888" }
            Rectangle { x: 10; y: 24; width: parent.width * 0.7; height: 5; radius: Theme.r(2.5); color: Qt.alpha(mini.tones.muted || "#888", 0.6) }
            Rectangle { anchors { right: parent.right; bottom: parent.bottom; margins: 9 } width: 34; height: 11; radius: Theme.r(5.5); color: mini.tones.accent || "#888" }
        }
        Rectangle { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 7 } width: parent.width * 0.34; height: 13; radius: Theme.r(6.5); color: Qt.alpha(mini.tones.surface || "#888", 0.85) }
    }
    // A mode option: `sides` are the desktops it shows, one or both
    component ModeCard: Item {
        id: card
        property string key: ""
        property string name: ""
        property string what: ""
        property var sides: []
        readonly property bool on: face.app.mode === key
        height: shot.height + 78
        activeFocusOnTab: true
        Accessible.role: Accessible.RadioButton; Accessible.name: name; Accessible.checked: on
        Keys.onSpacePressed: face.app.setMode(key)
        Keys.onReturnPressed: face.app.setMode(key)
        Slab { anchors.fill: parent; hot: mouse.containsMouse; picked: card.on; focused: card.activeFocus }
        Row {
            id: shot
            x: 12; y: 12; width: parent.width - 24; height: face.slim ? 120 : Math.round(width * 0.78); spacing: 6
            Repeater {
                model: card.sides
                Mini {
                    required property string modelData
                    readonly property var look: face.app.look
                    width: (shot.width - 6 * (card.sides.length - 1)) / card.sides.length; height: shot.height
                    tones: (look ? modelData === "night" ? look.darkColors : look.lightColors : null) || ({})
                    picture: look ? modelData === "night" ? look.wallpaperNight : look.wallpaper : ""
                }
            }
        }
        Column {
            x: 14; y: shot.y + shot.height + 12; width: parent.width - 28 - 30; spacing: 1
            Say { width: parent.width; size: 15; strong: 660; text: card.name }
            Say { width: parent.width; quiet: true; size: 12.5; text: card.what }
        }
        Rectangle {
            anchors { right: parent.right; rightMargin: 14; bottom: parent.bottom; bottomMargin: 22 }
            width: 22; height: 22; radius: Theme.r(11); color: card.on ? Theme.red : "transparent"; border { width: card.on ? 0 : 1.5; color: Theme.creamA(0.25) }
            VIcon { visible: card.on; anchors.centerIn: parent; name: "check"; size: 14; color: Theme.redText }
        }
        MouseArea { id: mouse; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.setMode(card.key) }
    }
    component Combo: FieldRow { property string keys: ""; KeyCaps { keys: parent.parent.keys } }

    Flickable {
        id: scroller
        anchors { fill: parent; leftMargin: Theme.rim; rightMargin: Theme.rim }
        topMargin: Theme.under; bottomMargin: 52 + 2 * Theme.rim
        contentWidth: width; contentHeight: pages.height
        boundsBehavior: Flickable.StopAtBounds
        Connections { target: face.app; function onStepChanged() { scroller.contentY = -scroller.topMargin; } }

        Column {
            id: pages
            width: scroller.width

            // 1 · Claro u oscuro
            Column {
                visible: face.app.step === 0
                width: parent.width; spacing: 16
                Head {
                    title: face.app.person ? qsTr("Hello, %1").arg(face.app.person) : qsTr("Hello")
                    text: qsTr("Make it yours in a minute. Changes apply right away, and you can change everything later in Settings.")
                }
                Columns { id: modeCols; width: pages.width; want: 240; count: 3 }
                Item {
                    width: parent.width; height: modeCols.tall(3, day.height)
                    ModeCard { id: day; x: modeCols.cellX(0); y: 0; width: modeCols.w; key: "light"; name: qsTr("Light"); what: qsTr("Bright, for daytime"); sides: ["day"] }
                    ModeCard { x: modeCols.cellX(1); y: modeCols.cellY(1, height); width: modeCols.w; key: "dark"; name: qsTr("Dark"); what: qsTr("Black, easy on the eyes"); sides: ["night"] }
                    ModeCard { x: modeCols.cellX(2); y: modeCols.cellY(2, height); width: modeCols.w; key: "auto"; name: qsTr("Automatic"); what: qsTr("Darkens only at night"); sides: ["day", "night"] }
                }
            }

            // 2 · Wallpaper
            Column {
                visible: face.app.step === 1
                width: parent.width; spacing: 16
                Head { title: qsTr("Choose your wallpaper"); text: qsTr("The ones with a circle change by themselves in dark mode.") }
                WallpaperPicker {
                    want: 240; tall: width < 740 ? 110 : Math.round(width * 0.165)
                    list: face.app.look ? face.app.look.wallpapers : []
                    chosen: face.app.wallpaper
                    own: face.app.own
                    onPicked: id => face.app.setWallpaper(id)
                }
                RoundButton { objectName: "row"; size: 40; soft: true; icon: "photos"; label: qsTr("Use one of my photos"); onClicked: face.app.launch("gallery") }
            }

            // 3 · Programs
            Column {
                visible: face.app.step === 2
                width: parent.width; spacing: 16
                Head { title: qsTr("Your programs"); text: qsTr("Programs come from the store here, no searching the web. Pick one to see its page.") }
                Columns { id: progCols; width: pages.width; want: 260; count: face.programs.length }
                Item {
                    width: parent.width; height: progCols.tall(face.programs.length, 72)
                    Repeater {
                        model: face.programs
                        Item {
                            id: prog
                            required property var modelData
                            required property int index
                            x: progCols.cellX(index); y: progCols.cellY(index, 72); width: progCols.w; height: 72
                            activeFocusOnTab: true
                            Accessible.role: Accessible.Button; Accessible.name: modelData.name
                            Keys.onReturnPressed: face.app.launch("store", "appstream:" + modelData.id)
                            Slab { anchors.fill: parent; hot: touch.containsMouse; focused: prog.activeFocus }
                            RoundImage { id: badge; x: 12; y: 12; width: 48; height: 48; radius: Theme.r(14); seed: prog.modelData.name; VIcon { anchors.centerIn: parent; name: prog.modelData.icon; size: 24; color: Theme.cream } }
                            Column {
                                x: 72; width: parent.width - 72 - 40; anchors.verticalCenter: parent.verticalCenter; spacing: 1
                                Say { width: parent.width; size: 14.5; strong: 640; text: prog.modelData.name }
                                Say { width: parent.width; quiet: true; size: 12.5; text: prog.modelData.what }
                            }
                            VIcon { anchors { right: parent.right; rightMargin: 14; verticalCenter: parent.verticalCenter } name: "forward"; size: 16; color: Theme.muted }
                            MouseArea { id: touch; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: face.app.launch("store", "appstream:" + prog.modelData.id) }
                        }
                    }
                }
                Section {
                    title: qsTr("Used something else on Windows?")
                    FieldRow {
                        text: qsTr("Type its name in the store")
                        hint: qsTr("If it isn't available here, it tells you what to use instead.")
                        RoundButton { size: 36; soft: true; icon: "store"; label: qsTr("Open the store"); onClicked: face.app.launch("store") }
                    }
                }
            }

            // 4 · What changes, which is very little
            Column {
                visible: face.app.step === 3
                width: parent.width; spacing: 16
                Head { title: qsTr("Almost everything is where you expect"); text: qsTr("The same keys as on Windows. Win is the one with its logo.") }
                Pairs {
                    Section {
                        title: qsTr("Getting around")
                        Combo { text: qsTr("Open Start and search"); keys: "Win" }
                        Combo { text: qsTr("Switch windows"); keys: "Alt Tab" }
                        Combo { text: qsTr("See all windows"); keys: "Win Tab" }
                        Combo { text: qsTr("Snap the window to one side"); keys: "Win ←" }
                        Combo { text: qsTr("Close the window"); keys: "Alt F4" }
                    }
                    Section {
                        title: qsTr("Everyday")
                        Combo { text: qsTr("Your files"); keys: "Win E" }
                        Combo { text: qsTr("Capture part of the screen"); keys: "Win Shift S" }
                        Combo { text: qsTr("What you copied"); keys: "Win V" }
                        Combo { text: qsTr("Emoji and symbols"); keys: "Win ." }
                        Combo { text: qsTr("Lock the computer"); keys: "Win L" }
                    }
                }
            }
        }
    }

    islands: [
        TopBar {
            win: face.app; behind: face.behind; title: "NakarOS"; showTitle: !face.slim || face.width < 420
            Item {
                width: visible ? tabs.implicitWidth + 8 : 0; height: 44
                visible: face.width >= 420
                Glass { visible: !Theme.angular; anchors.fill: parent; behind: face.behind }
                Segments {
                    id: tabs
                    anchors.centerIn: parent
                    pad: face.slim ? 9 : 14
                    current: String(face.app.step)
                    options: face.names.map((n, i) => ({ id: String(i), label: n }))
                    onPicked: id => face.app.go(Number(id))
                }
            }
        },
        Item {
            objectName: "wide"
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: Theme.rim }
            height: 52
            Glass { anchors.fill: parent; behind: face.behind }
            RoundButton { visible: face.app.step > 0; x: 6; anchors.verticalCenter: parent.verticalCenter; size: 40; icon: "back"; label: face.slim ? "" : qsTr("Back"); tip: face.slim ? qsTr("Back") : ""; onClicked: face.app.go(face.app.step - 1) }
            Row {
                anchors.centerIn: parent; spacing: 8
                Repeater {
                    model: face.app.steps
                    Rectangle {
                        required property int index
                        readonly property bool on: index === face.app.step
                        width: on ? 24 : 8; height: 8; radius: Theme.r(4); color: on ? Theme.red : Theme.creamA(0.2)
                        Behavior on width { enabled: !Theme.plain; NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }
                    }
                }
            }
            RoundButton { anchors { right: parent.right; rightMargin: 6; verticalCenter: parent.verticalCenter } size: 40; filled: true; label: face.app.step < face.app.steps - 1 ? qsTr("Next") : qsTr("Get started"); onClicked: face.app.next() }
        }
    ]
}
