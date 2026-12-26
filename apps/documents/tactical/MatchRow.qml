import QtQuick
import Nakar.Parts
import Nakar.Files
import ".."
import "Families.js" as Families

// A document as a row of a match history, in the color of its family: cover, emblem, type, name, size and folder, the last thing that
// happened to it in the middle, and its first page fading in on the right.
Item {
    id: row
    required property var app
    required property var entry
    readonly property bool picked: app.sel.picked[entry.path] === true
    readonly property color tint: Families.of(entry.group).row
    readonly property color ink: Families.of(entry.group).ink
    readonly property var at: { const p = (app.prefs.get("places") || {})[entry.path]; return p && p.of > 1 ? p : null; }
    readonly property bool today: new Date(entry.when).toDateString() === new Date().toDateString()
    readonly property bool narrow: width < 560
    readonly property bool tiny: width < 360
    readonly property string kind: (({ pdf: qsTr("PDF document"), sheet: qsTr("Spreadsheet"), slides: qsTr("Presentation") })[entry.group] || (["txt", "md", "log"].indexOf(entry.suffix) >= 0 ? qsTr("Plain text") : qsTr("Text document"))).toUpperCase()
    readonly property string word: (at ? at.end ? qsTr("Read", "finished") : qsTr("Page %1 of %2").arg(at.page + 1).arg(at.of)
        : ({ opened: qsTr("Opened", "document"), added: qsTr("Added", "document"), extracted: qsTr("Extracted", "document"), created: qsTr("Created", "document"), edited: qsTr("Edited", "document") })[entry.why] || "").toUpperCase()
    readonly property var when: {
        const d = new Date(entry.when), n = new Date(), days = Math.round((new Date(n.getFullYear(), n.getMonth(), n.getDate()) - new Date(d.getFullYear(), d.getMonth(), d.getDate())) / 864e5);
        const top = days <= 0 ? qsTr("Today") : days === 1 ? qsTr("Yesterday") : days < 7 ? qsTr("%1 days ago").arg(days) : d.toLocaleDateString(Qt.locale(), "d MMM").replace(".", "");   // untranslated
        return [top.toUpperCase(), days < 7 ? Qt.formatTime(d, "HH:mm") : String(d.getFullYear())];
    }
    readonly property url cover: app.listing.picture(entry)
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0; color: pick.hovered ? Qt.lighter(row.tint, 1.25) : row.tint }
            GradientStop { position: 0.6; color: row.tint }
            GradientStop { position: 1; color: Theme.fade(row.tint, 0.5) }
        }
    }
    Item {
        visible: !row.narrow
        x: parent.width * 0.6; width: parent.width - x; height: parent.height; clip: true
        Image { id: map; anchors.fill: parent; opacity: 0.22; source: row.cover; sourceSize.width: 420; fillMode: Image.PreserveAspectCrop; verticalAlignment: Image.AlignTop; asynchronous: true }
        Text { visible: map.status !== Image.Ready; anchors.right: parent.right; anchors.rightMargin: 56; anchors.verticalCenter: parent.verticalCenter; anchors.verticalCenterOffset: 6; text: row.entry.suffix.toUpperCase(); color: Qt.rgba(1, 1, 1, 0.07); font.family: Theme.display; font.pixelSize: 96 }
        Rectangle {
            anchors.fill: parent
            gradient: Gradient {
                orientation: Gradient.Horizontal
                GradientStop { position: 0; color: row.tint }
                GradientStop { position: 0.55; color: Theme.fade(row.tint, 0.35) }
                GradientStop { position: 1; color: Theme.fade(row.tint, 0.15) }
            }
        }
    }
    Rectangle { width: 4; height: parent.height; color: row.picked ? Theme.cream : row.ink }
    Item {
        id: face
        visible: !row.tiny
        x: 4; width: visible ? 70 : 0; height: parent.height; clip: true
        Rectangle { anchors.fill: parent; color: Qt.rgba(0, 0, 0, 0.22) }
        Image { id: pic; x: 9; y: 7; width: 52; height: parent.height - 7; source: row.cover; sourceSize.width: 160; fillMode: Image.PreserveAspectCrop; verticalAlignment: Image.AlignTop; asynchronous: true; mipmap: true }
        Title { visible: pic.status !== Image.Ready; anchors.centerIn: parent; anchors.verticalCenterOffset: 2; text: row.entry.suffix.toUpperCase(); size: text.length > 3 ? 22 : 28; color: Theme.cream }
    }
    Item {      // the emblem, full if it was today
        id: emblem
        visible: row.width >= 640
        x: face.x + face.width + 16; width: visible ? 40 : 0; height: parent.height
        Rectangle { anchors.centerIn: parent; width: 26; height: 26; rotation: 45; color: "transparent"; border.width: 2.5; border.color: Theme.cream; antialiasing: true }
        Rectangle { anchors.centerIn: parent; width: 12; height: 12; rotation: 45; color: row.entry.why === "opened" && row.today ? Theme.cream : "transparent"; border.width: 2; border.color: Theme.cream; antialiasing: true }
        Repeater { model: [[0, -22], [22, 0], [0, 22], [-22, 0]]; Rectangle { required property var modelData; x: emblem.width / 2 + modelData[0] - 2; y: emblem.height / 2 + modelData[1] - 2; width: 4; height: 4; rotation: 45; color: Theme.cream; antialiasing: true } }
    }
    Column {
        id: facts
        x: (emblem.visible ? emblem.x + emblem.width : face.x + face.width) + 16; width: (result.visible ? result.x - 18 : row.width - 56) - x
        anchors.verticalCenter: parent.verticalCenter; spacing: 3
        Text { width: parent.width; elide: Text.ElideRight; text: row.kind; color: Theme.creamA(0.6); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.DemiBold; font.letterSpacing: 1 }
        Text { width: parent.width; elide: Text.ElideMiddle; textFormat: Text.PlainText; text: Format.stem(row.entry.name) || row.entry.name; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 15; font.weight: Font.DemiBold; font.letterSpacing: 0.3 }
        Row {
            spacing: 8
            Rectangle {
                width: weight.implicitWidth + 12; height: 15; color: Qt.rgba(0, 0, 0, 0.3)
                Row {
                    id: weight
                    anchors.centerIn: parent; spacing: 5
                    Text { anchors.verticalCenter: parent.verticalCenter; text: qsTr("Weight", "file").toUpperCase(); color: Theme.creamA(0.55); font.family: Theme.ui; font.pixelSize: 9; font.weight: Font.Bold; font.letterSpacing: 0.8 }
                    Text { anchors.verticalCenter: parent.verticalCenter; text: Format.human(row.entry.size); color: Theme.cream; font.family: Theme.ui; font.pixelSize: 10; font.weight: Font.Bold }
                }
            }
            Text { width: Math.max(0, Math.min(implicitWidth, facts.width - weight.implicitWidth - 20)); elide: Text.ElideMiddle; textFormat: Text.PlainText; text: row.entry.meta; color: Theme.creamA(0.42); font.family: Theme.ui; font.pixelSize: 11 }
        }
    }
    Column {
        id: result
        visible: row.width >= 260
        width: 110; x: row.narrow ? parent.width - width - 52 : Math.round(parent.width * 0.655 - width / 2)
        anchors.verticalCenter: parent.verticalCenter
        readonly property int side: row.narrow ? Text.AlignRight : Text.AlignHCenter
        Text { width: parent.width; horizontalAlignment: result.side; text: row.when[0]; color: row.ink; font.family: Theme.ui; font.pixelSize: 19; fontSizeMode: Text.HorizontalFit; minimumPixelSize: 12; font.weight: Font.Bold; font.letterSpacing: 0.6 }
        Text { width: parent.width; horizontalAlignment: result.side; text: row.when[1]; color: Theme.cream; font.family: Theme.ui; font.pixelSize: 14; font.weight: Font.DemiBold; font.letterSpacing: 0.5 }
        Text { visible: row.narrow; width: parent.width; horizontalAlignment: Text.AlignRight; text: row.word; color: Theme.creamA(0.6); font.family: Theme.ui; font.pixelSize: 9; font.weight: Font.Bold; font.letterSpacing: 0.5 }
    }
    Text {
        visible: !row.narrow
        anchors.right: go.left; anchors.rightMargin: 12; anchors.verticalCenter: parent.verticalCenter
        text: row.word; color: row.at && !row.at.end || row.entry.why === "opened" && row.today ? Theme.gold : Theme.creamA(0.6); font.family: Theme.ui; font.pixelSize: 11; font.weight: Font.Bold; font.letterSpacing: 0.5
    }
    VIcon { visible: row.app.isStarred(row.entry.path); x: 7; y: 3; name: "star"; size: 13; color: Theme.gold }
    Rectangle { visible: !!row.at; anchors.bottom: parent.bottom; x: 4; height: 2; width: row.at ? (parent.width - 4) * (row.at.end ? 1 : row.at.page / Math.max(1, row.at.of - 1)) : 0; color: row.ink }
    Rectangle { visible: row.picked; anchors.fill: parent; color: "transparent"; border.width: 1; border.color: Theme.cream }
    Pick { id: pick; app: row.app; entry: row.entry; face: row }
    Rectangle {
        id: go
        visible: row.width >= 200
        anchors.right: parent.right; anchors.rightMargin: 6; anchors.verticalCenter: parent.verticalCenter; width: 32; height: parent.height - 12
        color: over.containsMouse ? Qt.rgba(1, 1, 1, 0.12) : Theme.navA(0.35); border.width: 1; border.color: over.containsMouse ? Theme.cream : Theme.creamA(0.3)
        VIcon { anchors.centerIn: parent; name: "folder"; size: 15; color: over.containsMouse ? Theme.white : Theme.creamA(0.6) }
        MouseArea { id: over; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: row.app.revealPath(row.entry.path) }
        Tip { shown: over.containsMouse; text: qsTr("Show in Files") }
    }
}
