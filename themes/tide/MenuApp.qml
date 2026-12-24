// An app menu, the same in the bar and launcher: its actions, pinning it, and its windows.
import QtQuick
import Nakar.Parts

Menu {
    id: root
    required property var nakar
    property var thing: null
    signal done()
    function to(id, x, y) {
        const i = nakar.apps.info(id), app = i.app ?? nakar.apps.entry(id), n = i.windows.length
        thing = i
        const l = []
        if (app) l.push({label: n ? qsTr("New window") : qsTr("Open"), icon: "newWindow", act: "open"})
        for (let k = 0; k < Math.min(6, app?.actions?.length ?? 0); k++) if (!/(new[- ]?window|nueva ventana)$/i.test(app.actions[k].name)) l.push({label: app.actions[k].name, act: "action:" + k})
        if (app) l.push({sep: true}, i.pinned ? {label: qsTr("Unpin from dock"), icon: "unpin", act: "drop"} : {label: qsTr("Pin to dock"), icon: "pin", act: "pin"})
        if (app && nakar.spareCard && !app.categories?.includes("Game")) l.push({label: qsTr("Open with the powerful graphics card"), icon: "bolt", act: "strong"})
        if (n) l.push({sep: true}, {label: n === 1 ? qsTr("Close the window") : qsTr("Close all %1 windows").arg(n), icon: "close", act: "close", danger: true})
        openAt(x, y, l)
    }
    onPicked: act => {
        const app = thing.app ?? nakar.apps.entry(thing.id)
        if (act === "open") nakar.apps.launch(app)
        else if (act === "strong") nakar.apps.launch(app, true)
        else if (act === "pin") nakar.apps.pin(app.id)
        else if (act === "drop") nakar.apps.unpin(app.id)
        else if (act === "close") thing.windows.map(w => w.row).sort((a, b) => b - a).forEach(r => nakar.windows.close(r))
        else nakar.apps.execute(app.actions[Number(act.slice(7))])
        if (act !== "pin" && act !== "drop") done()
    }
}
