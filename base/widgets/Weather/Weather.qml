import QtQuick
import Nakar.Widgets

Widget {
    id: root
    front: Qt.resolvedUrl("Face.qml")

    readonly property var s: nakar.sky
    readonly property var t: s.now
    readonly property bool has: t.degrees !== undefined
    // With no city, or by clicking its name, type another one
    property bool choosing: false
    readonly property bool searching: !s.placed || choosing
    readonly property bool keys: searching
    property var places: []
    property string notice: ""
    property bool waiting: false

    readonly property string city: has ? t.place.name : ""
    readonly property string degrees: has ? t.degrees + "°" : ""
    readonly property string icon: has ? s.icon(t.sky, t.night) : "cloud"
    readonly property string word: has ? s.word(t.sky, t.night) : ""
    readonly property string detail: {
        if (!has) return ""
        const l = t.rain
        if (l && !s.wet) return (l.snow ? qsTr("Snow around %1") : qsTr("Rain around %1")).arg(s.about(l.hour))
        if (t.old) return qsTr("From a while ago, no internet")
        return Math.abs(t.sensation - t.degrees) >= 2 ? qsTr("Feels like %1°").arg(t.sensation) : t.days[0] ? qsTr("High %1° · low %2°").arg(t.days[0].max).arg(t.days[0].min) : ""
    }
    // Bottom row: {title, icon, value, rain}
    readonly property var list: {
        if (!has) return []
        if (options.show === "days")
            return t.days.slice(1).map(d => ({title: short(d.day), icon: s.icon(d.sky, false), value: d.max + "°", lesser: d.min + "°", wets: d.rain >= 55}))
        return t.hours.filter((h, i) => i > 0 && i % 2 === 0).map(h => ({title: s.hour(h.hour).replace(/[:.]00/, ""), icon: s.icon(h.sky, h.night), value: h.degrees + "°", lesser: "", wets: h.rain >= 55}))
    }
    function short(d) { const n = Qt.locale().dayName(d, Locale.ShortFormat).replace(".", ""); return n[0].toUpperCase() + n.slice(1) }

    function search(text) {
        if (text.trim().length < 2) { places = []; return }
        waiting = true; notice = ""
        s.find(text.trim(), (l, error) => { waiting = false; places = l; notice = error || (l.length ? "" : qsTr("I can’t find that city")) })
    }
    function choose(place) { s.choose(place); places = []; choosing = false }
    function change() { places = []; notice = ""; choosing = true }
    function leave() { places = []; notice = ""; choosing = false }
}
