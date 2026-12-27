// The programs of the first day, by what they are for. They are put in the person's account while installing, as the Store would.
import QtQuick
import Nakar.Parts
import "Ink.js" as Ink
import "../Shop.js" as Shop

Item {
    id: step
    required property var app
    required property var face
    property int kind: 1
    readonly property var kinds: ({ internet: qsTr("Internet"), office: qsTr("Office"), talk: qsTr("Talking"), media: qsTr("Music and video"), games: qsTr("Games"), create: qsTr("Creating"), code: qsTr("Coding") })
    readonly property var whats: ({
        browser: qsTr("Browser"), google: qsTr("Google's browser"), noads: qsTr("A browser without ads"), office: qsTr("Documents, sheets, and slides"), mail: qsTr("Mail and calendar"), likeoffice: qsTr("The closest one to Office"), notes: qsTr("Linked notes"),
        zapzap: qsTr("With ZapZap"), messages: qsTr("Messages"), voice: qsTr("Voice and communities"), meetings: qsTr("Meetings"), "private": qsTr("Private messages"), video: qsTr("Opens any video"), music: qsTr("Music online"), sound: qsTr("Record and edit sound"),
        steam: qsTr("Your games"), heroic: qsTr("Games from Epic and GOG"), minecraft: qsTr("Minecraft"), windows: qsTr("Windows programs"), photos: qsTr("Edit photos"), paint: qsTr("Draw and paint"), logos: qsTr("Logos and illustration"), three: qsTr("3D animation"),
        cut: qsTr("Edit videos"), record: qsTr("Record and stream"), vscode: qsTr("Microsoft's editor"), zed: qsTr("A very fast editor"), containers: qsTr("Containers") })      // untranslated: Minecraft
    function flip(id) { app.programs = app.programs.includes(id) ? app.programs.filter(p => p !== id) : app.programs.concat([id]); }
    Rectangle {
        anchors.horizontalCenter: parent.horizontalCenter; y: 152; width: 850; height: Math.min(424, step.height - y - 116); radius: 28; color: Ink.fill; border { width: 1; color: Ink.line }
        Column {
            x: 10; y: 10; width: 236; spacing: 2
            Repeater {
                model: Shop.kinds
                Tap {
                    id: kind
                    required property var modelData
                    required property int index
                    readonly property int many: modelData.list.filter(a => step.app.programs.includes(a.id)).length
                    width: 236; height: 54; radius: 16; bare: true; name: step.kinds[modelData.id]; role: Accessible.PageTab
                    color: step.kind === index ? "#2bbee8e8" : hot ? "#21bee8e8" : "transparent"
                    onClicked: step.kind = index
                    VIcon { x: 16; anchors.verticalCenter: parent.verticalCenter; name: kind.modelData.icon; size: 20; color: Ink.foam }
                    Line { x: 48; width: parent.width - x - 44; anchors.verticalCenter: parent.verticalCenter; strong: 620; text: kind.name }
                    Rectangle { visible: kind.many > 0; anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } width: 24; height: 24; radius: 12; color: Ink.foam; Line { anchors.centerIn: parent; size: 13; strong: 750; color: Ink.deep; text: kind.many } }
                }
            }
        }
        Rectangle { x: 256; width: 1; height: parent.height; color: Ink.line }
        Roll {
            id: goods
            x: 267; y: 10; width: parent.width - x - 10; height: parent.height - 20; back: "#1c434c"; spacing: 2
            model: Shop.kinds[step.kind].list
            delegate: Tap {
                id: good
                required property var modelData
                readonly property bool ours: !modelData.id
                readonly property bool taken: step.app.programs.includes(modelData.id)
                width: ListView.view.width - 10; height: 66; radius: 18; bare: true; enabled: !ours; name: modelData.name; role: Accessible.CheckBox; Accessible.checked: taken
                color: hot ? "#21bee8e8" : "transparent"
                onClicked: step.flip(modelData.id)
                Rectangle { x: 14; anchors.verticalCenter: parent.verticalCenter; width: 42; height: 42; radius: 13; color: good.modelData.color; scale: good.hot && !Theme.plain ? 1.07 : 1; Behavior on scale { NumberAnimation { duration: 180; easing.type: Easing.OutBack } } VIcon { anchors.centerIn: parent; name: good.modelData.icon; size: 22; color: Ink.deep } }
                Column { x: 72; width: parent.width - x - 150; anchors.verticalCenter: parent.verticalCenter; spacing: 1; Line { width: parent.width; strong: 640; text: good.modelData.name } Line { width: parent.width; quiet: true; size: 14; text: step.whats[good.modelData.what] } }
                Line { anchors { right: mark.left; rightMargin: 14; verticalCenter: parent.verticalCenter } quiet: true; size: 14; text: good.ours ? qsTr("Already here") : qsTr("%1 MB").arg(good.modelData.mb) }
                Rectangle {
                    id: mark
                    visible: !good.ours
                    anchors { right: parent.right; rightMargin: good.ours ? -10 : 16; verticalCenter: parent.verticalCenter } width: good.ours ? 0 : 25; height: 25; radius: 13; color: good.taken ? Ink.foam : "transparent"; border { width: 1.8; color: good.taken || good.hot ? Ink.foam : "#61d6f0f0" }
                    VIcon { anchors.centerIn: parent; name: "check"; size: 14; weight: 2.4; color: Ink.deep; scale: good.taken ? 1 : 0; Behavior on scale { enabled: !Theme.plain; NumberAnimation { duration: 180; easing.type: Easing.OutBack } } }
                }
            }
        }
    }
}
