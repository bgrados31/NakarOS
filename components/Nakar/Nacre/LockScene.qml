import QtQuick
import Nakar.Parts

// The lock screen in miniature, with its photo and its style: { clock: { place, size, stack, color }, veil, card }.
// Same measurements as lock/org.nakar.lock (LockScreen.qml), at scale.
Item {
    id: scene
    property var style: ({})
    property string back: ""             // the photo: path or full URL
    property var pal: ({})               // the theme's colors: surface, raised, text, muted, accent
    property bool dark: false
    property string person: ""
    property real radius: Theme.r(20)
    property size screen: Qt.size(1400, 788)
    readonly property real k: width / screen.width
    readonly property var clock: style && style.clock || ({})
    readonly property string place: ["top", "left", "corner"].includes(clock.place) ? clock.place : "center"
    readonly property real big: typeof clock.size === "number" ? clock.size : 1
    readonly property bool bare: !!style && style.card === "bare"
    readonly property bool side: place === "left" || place === "corner"
    readonly property color accent: pal.accent || Theme.red
    readonly property color ink: bare ? "#ffffff" : pal.text || Theme.cream
    implicitHeight: Math.round(width * screen.height / screen.width)

    RoundImage {
        anchors.fill: parent; radius: scene.radius; pixels: 960; seed: "lock"
        source: !scene.back ? "" : scene.back.indexOf("://") >= 0 ? scene.back : Format.url(scene.back)
    }
    Rectangle { anchors.fill: parent; radius: scene.radius; color: Qt.rgba(0, 0, 0, scene.style && typeof scene.style.veil === "number" ? scene.style.veil : scene.dark ? 0.42 : 0.16) }

    component Hours: Column {
        id: hours
        property int align: Text.AlignHCenter
        spacing: 4 * scene.k
        readonly property var parts: /^(.*\d)(\D*)$/.exec(LocalTime.time(new Date())) ?? ["", "", ""]
        readonly property color ink: scene.clock.color === "accent" ? scene.accent : "#ffffff"
        Row {
            x: hours.align === Text.AlignLeft ? 0 : Math.round((parent.width - width) / 2)
            spacing: figures.font.pixelSize * 0.12
            Text {
                id: figures
                horizontalAlignment: hours.align
                text: scene.clock.stack ? hours.parts[1].replace(/[^\d]+/, "\n") : hours.parts[1]
                lineHeight: scene.clock.stack ? 0.86 : 1
                color: hours.ink
                style: Text.Raised; styleColor: Qt.rgba(0, 0, 0, 0.22)
                font { family: Theme.ui; pixelSize: Math.max(8, Math.round(76 * scene.big * (scene.clock.stack ? 1.3 : 1) * scene.k)); weight: Font.Bold }
            }
            Text {
                visible: text !== "" && !scene.clock.stack
                anchors.baseline: figures.baseline
                text: hours.parts[2].trim(); color: hours.ink
                style: Text.Raised; styleColor: Qt.rgba(0, 0, 0, 0.22)
                font { family: Theme.ui; pixelSize: Math.max(5, Math.round(figures.font.pixelSize * 0.36)); weight: Font.DemiBold }
            }
        }
        Text {
            width: parent.width; horizontalAlignment: hours.align
            text: { const d = Qt.locale().toString(new Date(), qsTr("dddd, MMMM d")); return d[0].toUpperCase() + d.slice(1); }
            color: "#ffffff"
            font { family: Theme.ui; pixelSize: Math.max(6, Math.round(18 * Math.max(1, scene.big * 0.85) * scene.k)); weight: Font.Medium }
        }
    }
    Hours {
        id: apart
        visible: scene.place !== "center"
        align: scene.side ? Text.AlignLeft : Text.AlignHCenter
        x: scene.side ? 64 * scene.k : (parent.width - width) / 2
        y: scene.place === "top" ? 96 * scene.k : scene.place === "corner" ? parent.height - height - 64 * scene.k : (parent.height - height) / 2
        width: scene.side ? parent.width / 2 - 96 * scene.k : parent.width - 128 * scene.k
    }
    Column {
        x: scene.side ? parent.width - width - Math.max(64 * scene.k, (parent.width / 2 - width) / 2) : (parent.width - width) / 2
        y: scene.place === "top" ? Math.min(parent.height - height - 64 * scene.k, Math.max(apart.y + apart.height + 24 * scene.k, parent.height * 0.72 - height / 2)) : (parent.height - height) / 2
        width: 380 * scene.k; spacing: 24 * scene.k
        Hours { visible: scene.place === "center"; width: parent.width }
        Rectangle {
            width: parent.width; height: 212 * scene.k; radius: 22 * scene.k
            color: scene.bare ? "transparent" : Theme.fade(scene.pal.surface || Theme.panel, 0.92)
            Row {
                anchors.horizontalCenter: parent.horizontalCenter
                y: 24 * scene.k; height: 44 * scene.k; spacing: 12 * scene.k
                Rectangle {
                    width: parent.height; height: width; radius: width / 2; color: Theme.fade(scene.accent, 0.35)
                    Text { anchors.centerIn: parent; text: (scene.person || "N").slice(0, 1).toUpperCase(); color: scene.ink; font { family: Theme.ui; pixelSize: Math.max(6, Math.round(18 * scene.k)); weight: Font.Bold } }
                }
                Text { visible: scene.person !== ""; anchors.verticalCenter: parent.verticalCenter; text: scene.person; color: scene.ink; font { family: Theme.ui; pixelSize: Math.max(6, Math.round(18 * scene.k)); weight: Font.DemiBold } }
            }
            Rectangle { x: 24 * scene.k; y: 84 * scene.k; width: parent.width - 2 * x; height: 44 * scene.k; radius: height / 2; color: Theme.fade(scene.pal.raised || "#ffffff", 0.95); border { width: 1; color: scene.accent } }
            Rectangle { x: 24 * scene.k; y: 144 * scene.k; width: parent.width - 2 * x; height: 44 * scene.k; radius: height / 2; color: scene.accent }
        }
    }
}
