// Notifies when something appears in a folder, without polling
import QtQuick
import Qt.labs.folderlistmodel

FolderListModel {
    id: watch
    property var known: null
    signal arrived(string name, string path)
    signal looked()
    showDirs: false; showHidden: false; sortField: FolderListModel.Unsorted
    function look() {
        if (status !== FolderListModel.Ready) return
        const now = ({})
        for (let i = 0; i < count; i++) now[get(i, "fileName")] = get(i, "filePath")
        const before = known
        known = now
        if (before) for (const n in now) if (!(n in before)) arrived(n, now[n])
        looked()
    }
    onCountChanged: look()
    onStatusChanged: look()
}
