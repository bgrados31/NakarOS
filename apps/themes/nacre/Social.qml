import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Friends: what they share, what I share, and who they are. Today, what the desktop wears; whatever is done with friends goes here.
ScrollPage {
    id: page
    required property var app
    readonly property var me: app.circle.me
    readonly property var friends: app.circle.friends
    readonly property var space: app.circle.space
    readonly property bool lost: app.circle.offline === true || friends.some(f => f.trouble === "offline")
    function about(f) {
        const who = f.user ? "@" + f.user + " · " : ""; // untranslated
        return who + (f.bond === "asks" ? qsTr("Wants to be your friend") : f.bond === "waiting" ? qsTr("Hasn’t accepted you yet") : f.bond === "gone" ? qsTr("No longer shares with you")
            : f.count === 0 ? qsTr("Hasn’t shared anything yet") : f.count === 1 ? qsTr("Shares one thing") : qsTr("Shares %1 things").arg(f.count));
    }

    Item {
        visible: !page.me
        width: parent.width; height: Math.max(welcome.height + 40, page.height - 2 * y - page.foot - 100)
        Column {
            id: welcome
            anchors.centerIn: parent; width: parent.width; spacing: 10
            Item {
                width: parent.width; height: hello.height
                Blank {
                    id: hello
                    icon: "people"; title: qsTr("Share with your friends"); action: qsTr("Sign in with Google or GitHub")
                    text: qsTr("Send them your themes and get theirs. When someone improves one, the others are told. Everything is locked on your computer and only your friends can open it.")
                    onClicked: page.app.act("enter")
                }
            }
            RoundButton { anchors.horizontalCenter: parent.horizontalCenter; label: qsTr("I have my twelve words"); onClicked: page.app.act("restore") }
        }
    }
    Notice { visible: page.app.circle.away === true; icon: "people"; title: qsTr("You’re in on another computer"); text: qsTr("Only the last one you came in on gets what’s new."); action: qsTr("Use this one"); strong: true; onClicked: page.app.act("here") }
    Notice { visible: page.app.sending !== ""; icon: "share"; title: qsTr("Sharing “%1”…").arg(page.app.sending); text: page.app.progress > 0 ? qsTr("%1 % done. Don’t close this window until it finishes.").arg(page.app.progress) : qsTr("If it’s large, it can take a few minutes. Don’t close this window until it finishes.") }
    Notice { visible: page.lost && !page.app.meeting; icon: "wifiOff"; title: qsTr("No connection"); text: qsTr("This is what was there last time. To get something you need internet."); action: qsTr("Try again"); onClicked: page.app.meet() }
    Pairs {
        visible: !!page.me
        Section {
            title: qsTr("Friends"); count: page.friends.length ? String(page.friends.length) : ""
            tools: RoundButton { size: 32; soft: true; icon: "plus"; label: qsTr("Add"); onClicked: page.app.act("add") }
            FieldRow { visible: !page.friends.length; text: qsTr("Nobody yet"); hint: qsTr("Add a friend by their username, or with the invitation they sent you.") }
            Repeater {
                model: page.friends
                FieldRow {
                    id: row
                    required property var modelData
                    text: modelData.name; hint: page.about(modelData)
                    RoundButton { visible: row.modelData.bond === "asks"; filled: true; label: qsTr("Accept"); onClicked: page.app.welcome(row.modelData) }
                    RoundButton { id: more; icon: "more"; tip: qsTr("More"); onClicked: { page.app.friend = row.modelData; page.app.menu.openFrom(more, page.app.friendMenu(row.modelData), true); } }
                }
            }
        }
        Section {
            title: qsTr("You")
            FieldRow {
                text: page.me ? page.me.name : ""; hint: page.me && page.me.user ? "@" + page.me.user : "" // untranslated
                RoundButton {
                    id: mine
                    icon: "more"; tip: qsTr("More")
                    onClicked: page.app.menu.openFrom(mine, [
                        { label: qsTr("Change your name"), icon: "person", act: "rename" }, { label: qsTr("Change your PIN"), icon: "lock", act: "pin" },
                        { label: qsTr("See your twelve words"), icon: "shield", act: "words" }, { sep: true }, { label: qsTr("Sign out on this computer"), icon: "exit", act: "leave" }, { label: qsTr("Delete your account"), icon: "trash", act: "erase" }], true)
                }
            }
            FieldRow { text: qsTr("Invite someone"); hint: qsTr("They write your username, or you send them an invitation."); RoundButton { soft: true; icon: "copy"; label: qsTr("Copy invitation"); onClicked: page.app.act("invite") } }
            FieldRow { visible: !!page.space; text: qsTr("What you share takes up"); value: page.space ? qsTr("%1 of %2").arg(Format.human(page.space.used)).arg(Format.human(page.space.used + page.space.left)) : "" }
        }
    }
    Repeater {
        model: page.friends
        PieceGrid { required property var modelData; app: page.app; title: qsTr("From %1").arg(modelData.name); list: page.app.all.filter(p => p.friend === modelData.id) }
    }
    PieceGrid { app: page.app; title: qsTr("Yours, and not on this computer"); list: page.app.all.filter(p => p.friend === "own") }
    PieceGrid { app: page.app; title: qsTr("What you share"); list: page.app.all.filter(p => p.own && p.shared) }
}
