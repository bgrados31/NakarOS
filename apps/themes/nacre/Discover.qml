import QtQuick
import Nakar.Parts
import Nakar.Nacre

// The first page: what the desktop wears now, and the latest that people have shared.
ScrollPage {
    id: page
    required property var app
    readonly property var theme: app.all.find(p => p.kind === "theme" && p.on) || null
    readonly property var lock: app.all.find(p => p.kind === "lock" && p.on) || null
    readonly property var wall: app.all.find(p => p.kind === "wallpaper" && p.on) || null
    readonly property var now: [theme, wall, lock].filter(p => p)

    PieceGrid { app: page.app; title: qsTr("On your desktop"); list: page.now }
    PieceGrid { app: page.app; title: qsTr("From your friends"); list: page.app.given; rows: 1; more: "social" }
    Reach { app: page.app; empty: !page.app.published.length }
    PieceGrid { app: page.app; title: qsTr("Themes from people"); list: page.app.fresh.filter(p => p.kind === "theme"); rows: 2; more: "theme" }
    PieceGrid { app: page.app; title: qsTr("Wallpapers from people"); list: page.app.fresh.filter(p => p.kind === "wallpaper"); rows: 2; more: "wallpaper" }
    PieceGrid { app: page.app; title: qsTr("Lock screens from people"); list: page.app.fresh.filter(p => p.kind === "lock"); rows: 1; more: "lock" }
}
