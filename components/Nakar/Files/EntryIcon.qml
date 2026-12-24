import QtQuick
import Nakar.Parts
import Nakar.Nacre

// How a file looks in Collection: its thumbnail if it has one, a folder in its place color, or a sheet with its kind.
Item {
    id: icon
    required property var app
    required property var entry
    property real size: 80
    property bool open: false
    readonly property bool pictured: pic.status === Image.Ready
    readonly property var place: entry.isDir ? app.places.byPath[entry.path] || null : null
    readonly property var tints: ({ download: "#f2a65e", docs: "#6f9fe8", image: "#e58bb0", music: "#a98cf0", video: "#ff8b6b", desktop: "#58b5e0", person: "#4cc3bd", trash: "#8fa3a8" })
    width: size; height: size
    FolderIcon { visible: icon.entry.isDir; anchors.centerIn: parent; size: icon.size; open: icon.open; glyph: icon.place ? icon.place.icon : ""; tint: icon.place && icon.tints[icon.place.icon] || "#4cc3bd" }
    FileIcon { visible: !icon.entry.isDir && !icon.pictured; anchors.centerIn: parent; size: icon.size; cat: icon.entry.cat; suffix: icon.entry.suffix; glyph: icon.entry.broken ? "exit" : Kinds.glyph(icon.entry.cat) }
    RoundImage {
        id: pic
        visible: icon.pictured
        anchors.fill: parent; cover: false; radius: Math.min(12, icon.size * 0.14)
        source: icon.app.listing.picture(icon.entry); pixels: icon.size <= 48 ? 96 : 320
    }
    VIcon { visible: icon.pictured && icon.entry.cat === "video" && icon.size >= 56; anchors.centerIn: parent; name: "play"; size: icon.size * 0.3; color: "#ffffff"; opacity: 0.92 }
}
