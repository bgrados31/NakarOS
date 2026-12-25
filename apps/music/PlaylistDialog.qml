import QtQuick
import Nakar.Parts
import Nakar.Nacre

// Reusable dialog for: add to playlist, create/rename playlist, open URL, or subscribe to an RSS podcast.
Dialog {
    id: dlg
    required property var app
    property string mode: "create"     // create | rename | addTrack | openUrl | saveQueue
    property string targetId: ""
    property var pendingTracks: []
    property string initialText: ""

    title: mode === "rename" ? qsTr("Rename playlist")
         : mode === "addTrack" ? qsTr("Add to playlist")
         : mode === "openUrl" ? qsTr("Open link or podcast")
         : mode === "saveQueue" ? qsTr("Save queue as playlist")
         : qsTr("New playlist")
    subtitle: mode === "openUrl"
            ? qsTr("Paste a video link, public playlist, or podcast RSS feed")
            : mode === "addTrack"
            ? qsTr("Pick an existing playlist or create a new one")
            : ""
    accept: mode === "rename" ? qsTr("Save")
          : mode === "openUrl" ? qsTr("Open")
          : mode === "addTrack" ? qsTr("Create & add")
          : qsTr("Create")
    canAccept: field.text.trim().length > 0
    boxWidth: 460

    function openCreate(tracks) {
        mode = "create";
        targetId = "";
        pendingTracks = tracks || [];
        initialText = "";
        field.text = "";
        error = "";
        popup();
        field.forceActiveFocus();
    }

    function openSaveQueue() {
        mode = "saveQueue";
        targetId = "";
        pendingTracks = [];
        initialText = "";
        field.text = "";
        error = "";
        popup();
        field.forceActiveFocus();
    }

    function openRename(id, currentName) {
        mode = "rename";
        targetId = id;
        pendingTracks = [];
        initialText = currentName || "";
        field.text = currentName || "";
        error = "";
        popup();
        field.forceActiveFocus();
    }

    function openAddTrack(track) {
        mode = "addTrack";
        targetId = "";
        pendingTracks = track ? [track] : [];
        initialText = "";
        field.text = "";
        error = "";
        app.loadPlaylists();
        popup();
    }

    function openUrl() {
        mode = "openUrl";
        targetId = "";
        pendingTracks = [];
        initialText = "";
        field.text = "";
        error = "";
        popup();
        field.forceActiveFocus();
    }

    onAccepted: {
        const val = field.text.trim();
        if (!val) return;
        if (mode === "create" || mode === "addTrack") {
            app.createPlaylist(val, pendingTracks);
            close();
        } else if (mode === "saveQueue") {
            app.saveQueueAsPlaylist(val);
            close();
        } else if (mode === "rename") {
            app.renamePlaylist(targetId, val);
            close();
        } else if (mode === "openUrl") {
            app.openUrl(val);
            close();
        }
    }

    Column {
        width: parent.width
        spacing: 12

        Column {
            visible: dlg.mode === "addTrack" && (dlg.app.playlists || []).length > 0
            width: parent.width
            spacing: 4
            Repeater {
                model: (dlg.app.playlists || []).filter(p => p.owned)
                Item {
                    id: plRow
                    required property var modelData
                    width: parent.width
                    height: 44
                    Slab { objectName: ""; anchors.fill: parent; radius: Theme.r(12); hot: plHov.containsMouse }
                    MouseArea {
                        id: plHov
                        anchors.fill: parent
                        hoverEnabled: true
                        cursorShape: Qt.PointingHandCursor
                        onClicked: {
                            dlg.app.addToPlaylist(plRow.modelData.id, dlg.pendingTracks);
                            dlg.close();
                        }
                    }
                    VIcon { x: 12; anchors.verticalCenter: parent.verticalCenter; name: "playlist"; size: 16; color: Theme.accentText }
                    Say { x: 38; width: parent.width - 110; anchors.verticalCenter: parent.verticalCenter; strong: 600; text: plRow.modelData.title }
                    Say { anchors.right: parent.right; anchors.rightMargin: 14; anchors.verticalCenter: parent.verticalCenter; quiet: true; size: 12; text: Format.plural(plRow.modelData.count || 0, qsTr("song"), qsTr("songs")) }
                }
            }
        }

        TextField {
            id: field
            width: parent.width
            hint: dlg.mode === "openUrl"
                           ? qsTr("https://…")
                           : dlg.mode === "addTrack"
                           ? qsTr("Or type a new playlist name")
                           : qsTr("Playlist name")
            onAccepted: if (dlg.canAccept) dlg.accepted()
        }
    }
}
