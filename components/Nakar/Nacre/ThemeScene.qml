import QtQuick
import Quickshell
import Nakar.Parts
import Nakar.Nako

// A theme's desktop in miniature, with its wallpaper and widgets in place.
// With `studio: true`, shows the theme's own bar (islands or full-width bar), the dock with real icons,
// a complete app window with real four corners and border, and Nako without overlapping the window.
Item {
    id: scene
    property var meta: null                  // the theme card, from Appearance
    property bool darkMode: false
    property var widgets: []
    property var infoOf: use => null
    property string chosen: ""
    property bool live: true                 // widgets can be clicked
    property size screen: Qt.size(1600, 900)
    signal picked(string use)

    // Theme studio mode: live overrides before saving
    property bool studio: false
    property bool islands: false             // three-island bar (Tide) vs. full-width bar
    property var liveColors: null
    property string liveFont: ""
    property real liveRadius: -1
    property var liveWindows: null
    property var liveMascot: null

    readonly property var basePal: !meta ? ({}) : darkMode && meta.hasDark ? meta.darkColors : meta.lightColors
    readonly property var pal: liveColors ? liveColors : (basePal || ({}))
    property string back: !meta ? "" : darkMode && meta.wallpaperNight ? meta.wallpaperNight : meta.wallpaper || ""
    readonly property real k: width / screen.width
    readonly property real topGap: 52
    readonly property real lowGap: 76
    readonly property bool square: !!meta && !!meta.angular
    readonly property string fam: liveFont || (meta && meta.font ? meta.font : Theme.ui)
    readonly property real uiRadius: liveRadius >= 0 ? liveRadius : (square ? 0 : 14)

    // Window properties for studio mode
    readonly property var winCfg: liveWindows || ({})
    readonly property real winRadRaw: {
        var r = winCfg.radius;
        if (Array.isArray(r) && r.length === 4) return Number(r[0]) || 0;
        if (typeof r === "number") return r;
        return uiRadius;
    }
    readonly property real winRad: Math.min(28, Math.round(winRadRaw * Math.max(0.65, scene.k * 1.9)))
    readonly property real winBorderW: winCfg.border && typeof winCfg.border.width === "number" ? winCfg.border.width : 1
    readonly property color winBorderC: {
        var bc = winCfg.border && winCfg.border.color ? String(winCfg.border.color) : "line";
        if (bc === "accent") return pal.accent || Theme.red;
        if (bc === "line") return pal.line || Theme.fade(pal.text || Theme.cream, 0.16);
        if (bc === "text") return pal.text || Theme.cream;
        if (bc === "muted") return pal.muted || Theme.muted;
        return bc;
    }
    readonly property real winShadow: typeof winCfg.shadow === "number" ? winCfg.shadow : 0.8
    readonly property real winTitleH: winCfg.title && typeof winCfg.title.height === "number" ? winCfg.title.height : 42
    readonly property string winTitleAlign: winCfg.title && winCfg.title.align === "center" ? "center" : "left"
    readonly property color accentLink: {
        var a = pal.accent || Theme.red;
        return darkMode ? Theme.mix(a, "#ffffff", 0.22) : Theme.mix(a, "#000000", 0.30);
    }
    readonly property string nowTime: LocalTime.time(new Date())
    readonly property var dockIcons: [
        "org.nakar.files",
        "org.nakar.gallery",
        "org.nakar.music",
        "org.nakar.documents",
        "org.nakar.settings"
    ]

    implicitHeight: Math.round(width * screen.height / screen.width)

    // Same calculation the desktop uses (base/Widgets.qml)
    function spot(p) {
        const w = screen.width, h = screen.height - topGap - lowGap, m = p.margin ?? 24, dx = p.dx ?? 0, dy = p.dy ?? 0, x = p.x ?? "left", y = p.y ?? "top";
        return Qt.point((x === "left" ? m + dx : x === "right" ? w - p.width - m - dx : (w - p.width) / 2 + dx) * k,
                        (topGap + (y === "top" ? m + dy : y === "bottom" ? h - p.height - m - dy : (h - p.height) / 2 + dy)) * k);
    }

    Rectangle {
        anchors.fill: parent
        radius: Theme.r(20)
        color: scene.pal.surface || "#141a24"
    }
    RoundImage {
        anchors.fill: parent; radius: Theme.r(20); pixels: 960
        visible: scene.back !== ""
        source: !scene.back ? "" : (scene.back.indexOf("://") >= 0 ? scene.back : "file://" + scene.back.replace(/\.(mp4|webm)$/i, ".jpg").split("/").map(encodeURIComponent).join("/"))
    }

    // Top bar: three islands (Tide) or full-width bar
    Item {
        id: barArea
        readonly property real gap: Math.max(6, 10 * scene.k)
        x: gap; y: gap; width: parent.width - 2 * gap; height: Math.max(scene.studio || !scene.islands ? 18 : 10, 38 * scene.k)

        // Full-width bar (themes without islands or gallery view)
        Rectangle {
            visible: !scene.islands
            anchors.fill: parent
            radius: scene.square ? 2 : Math.min(height / 2, scene.uiRadius * 0.6)
            color: Theme.fade(scene.pal.raised || "#ffffff", 0.86)
            border { width: scene.studio ? 1 : 0; color: Theme.fade(scene.pal.line || scene.pal.text || "#888888", 0.25) }
            Text {
                visible: scene.studio
                anchors.centerIn: parent
                text: scene.nowTime
                color: scene.pal.text || "#1b1b1b"
                font { family: scene.fam; pixelSize: Math.max(9, Math.round(barArea.height * 0.56)); weight: 650 }
            }
            Row {
                visible: scene.studio
                anchors { right: parent.right; rightMargin: 8; verticalCenter: parent.verticalCenter }
                spacing: 5
                VIcon { name: "wifi"; size: Math.max(9, Math.round(barArea.height * 0.54)); color: scene.pal.text || "#1b1b1b" }
                VIcon { name: "speaker"; size: Math.max(9, Math.round(barArea.height * 0.54)); color: scene.pal.text || "#1b1b1b" }
                VIcon { name: "battery"; size: Math.max(9, Math.round(barArea.height * 0.54)); color: scene.pal.text || "#1b1b1b" }
            }
        }

        // Three islands (Tide and derivatives): left, clock in center, status on right
        Item {
            visible: scene.islands
            anchors.fill: parent
            readonly property real pillR: height / 2
            readonly property color pillBg: Theme.fade(scene.pal.raised || "#ffffff", 0.88)
            readonly property color pillBorder: Theme.fade(scene.pal.line || scene.pal.text || "#888888", 0.30)

            // Isla izquierda
            Rectangle {
                height: parent.height; width: scene.studio ? Math.max(46, Math.round(leftLbl.implicitWidth + 18)) : 260 * scene.k; radius: parent.pillR
                color: parent.pillBg; border { width: 1; color: parent.pillBorder }
                Row {
                    visible: scene.studio
                    anchors.centerIn: parent; spacing: 4
                    Rectangle { width: 6; height: 6; radius: 3; anchors.verticalCenter: parent.verticalCenter; color: scene.pal.accent || Theme.red }
                    Text {
                        id: leftLbl
                        text: qsTr("Home")
                        color: scene.pal.text || "#1b1b1b"
                        font { family: scene.fam; pixelSize: Math.max(9, Math.round(barArea.height * 0.52)); weight: 620 }
                    }
                }
            }
            // Isla central: hora actual
            Rectangle {
                anchors.horizontalCenter: parent.horizontalCenter
                height: parent.height; width: scene.studio ? Math.max(54, Math.round(timeLbl.implicitWidth + 22)) : 300 * scene.k; radius: parent.pillR
                color: parent.pillBg; border { width: 1; color: parent.pillBorder }
                Text {
                    id: timeLbl
                    visible: scene.studio
                    anchors.centerIn: parent
                    text: scene.nowTime
                    color: scene.pal.text || "#1b1b1b"
                    font { family: scene.fam; pixelSize: Math.max(9, Math.round(barArea.height * 0.55)); weight: 700 }
                }
            }
            // Right island: computer status
            Rectangle {
                anchors.right: parent.right
                height: parent.height; width: scene.studio ? Math.max(58, statusRow.implicitWidth + 16) : 260 * scene.k; radius: parent.pillR
                color: parent.pillBg; border { width: 1; color: parent.pillBorder }
                Row {
                    id: statusRow
                    visible: scene.studio
                    anchors.centerIn: parent; spacing: 5
                    VIcon { name: "wifi"; size: Math.max(9, Math.round(barArea.height * 0.52)); color: scene.pal.text || "#1b1b1b" }
                    VIcon { name: "speaker"; size: Math.max(9, Math.round(barArea.height * 0.52)); color: scene.pal.text || "#1b1b1b" }
                    VIcon { name: "battery"; size: Math.max(9, Math.round(barArea.height * 0.52)); color: scene.pal.text || "#1b1b1b" }
                }
            }
        }
    }

    // Bottom dock with real icons in studio mode
    Rectangle {
        id: dockRect
        anchors.horizontalCenter: parent.horizontalCenter
        y: parent.height - height - Math.max(6, 10 * scene.k)
        width: scene.studio ? Math.min(parent.width - 24, dockRow.implicitWidth + 20) : Math.min(parent.width - 24, Math.max(110, 460 * scene.k))
        height: scene.studio ? Math.max(26, Math.round(48 * scene.k)) : Math.max(16, 56 * scene.k)
        radius: scene.square ? 0 : Math.min(height / 2, Math.max(8, scene.uiRadius * 0.7))
        color: Theme.fade(scene.pal.raised || "#ffffff", 0.86)
        border { width: scene.studio ? 1 : 0; color: Theme.fade(scene.pal.line || scene.pal.text || "#888888", 0.30) }
        Row {
            id: dockRow
            visible: scene.studio
            anchors.centerIn: parent
            spacing: Math.max(6, Math.round(10 * scene.k))
            Repeater {
                model: scene.dockIcons
                Item {
                    id: dIcon
                    required property string modelData
                    readonly property real side: Math.max(16, Math.round(dockRect.height * 0.72))
                    width: side; height: side
                    Image {
                        id: dImg
                        anchors.fill: parent
                        source: Format.url(Theme.builtinDir + "/../brand/icons/" + dIcon.modelData + ".svg")
                        sourceSize: Qt.size(Math.ceil(width * 2), Math.ceil(height * 2))
                        fillMode: Image.PreserveAspectFit
                        smooth: true; mipmap: true
                    }
                    Rectangle {
                        visible: dImg.status !== Image.Ready
                        anchors.fill: parent
                        radius: Math.min(width / 2, Math.max(3, scene.uiRadius * 0.35))
                        color: Theme.fade(scene.pal.accent || Theme.red, 0.22)
                        VIcon { anchors.centerIn: parent; name: "app"; size: Math.round(parent.width * 0.6); color: scene.pal.accent || Theme.red }
                    }
                }
            }
        }
    }

    // Real app window + Nako (studio mode only)
    Item {
        id: deskMid
        visible: scene.studio
        anchors {
            left: parent.left; right: parent.right
            top: barArea.bottom; bottom: dockRect.top
            leftMargin: Math.max(10, 18 * scene.k)
            rightMargin: Math.max(8, 14 * scene.k)
            topMargin: Math.max(6, 12 * scene.k)
            bottomMargin: Math.max(6, 12 * scene.k)
        }

        // Nako on the right, separated from the window even when narrow
        Nako {
            id: nakoPreview
            visible: scene.studio
            anchors { right: parent.right; bottom: parent.bottom }
            size: Math.max(30, Math.min(54, Math.round(Math.min(parent.height * 0.42, parent.width * 0.16))))
            look: scene.liveMascot && scene.liveMascot.look === "pixel" ? "pixel" : "soft"
            tone: Colors.tone(scene.liveMascot ? scene.liveMascot.color : "", scene.pal.accent || Theme.red); shine: Colors.shine(tone)
            still: true
            live: false
        }

        Item {
            id: sampleWin
            anchors.verticalCenter: parent.verticalCenter
            x: 0
            width: Math.max(170, parent.width - nakoPreview.width - 12)
            height: Math.min(parent.height, Math.max(138, Math.round(parent.height * 0.94)))

            // Window shadow
            Rectangle {
                visible: scene.winShadow > 0.02
                anchors.fill: parent
                anchors.topMargin: Math.round(4 * scene.winShadow)
                anchors.bottomMargin: -Math.round(6 * scene.winShadow)
                anchors.leftMargin: -Math.round(3 * scene.winShadow)
                anchors.rightMargin: -Math.round(3 * scene.winShadow)
                radius: scene.winRad > 0 ? scene.winRad + 3 : 0
                color: Theme.fade("#000000", Math.min(0.42, 0.16 * scene.winShadow))
            }

            // Rounded background on all four corners
            Rectangle {
                id: winBody
                anchors.fill: parent
                radius: scene.winRad
                color: scene.pal.surface || "#f3f3f3"

                // Title bar respecting the curved top corners
                Item {
                    id: winBar
                    width: parent.width
                    height: Math.max(22, Math.round(scene.winTitleH * Math.max(0.56, scene.k * 1.35)))

                    Rectangle {
                        anchors.fill: parent
                        radius: winBody.radius
                        color: scene.pal.raised || "#ffffff"
                    }
                    Rectangle {
                        visible: winBody.radius > 0
                        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                        height: Math.min(Math.floor(parent.height / 2), winBody.radius)
                        color: scene.pal.raised || "#ffffff"
                    }

                    Text {
                        anchors {
                            verticalCenter: parent.verticalCenter
                            left: scene.winTitleAlign === "left" ? parent.left : undefined
                            leftMargin: 12
                            horizontalCenter: scene.winTitleAlign === "center" ? parent.horizontalCenter : undefined
                        }
                        width: Math.max(40, parent.width - 74)
                        horizontalAlignment: scene.winTitleAlign === "center" ? Text.AlignHCenter : Text.AlignLeft
                        elide: Text.ElideRight
                        text: qsTr("Settings")
                        color: scene.pal.text || "#1b1b1b"
                        font { family: scene.fam; pixelSize: Math.max(10, Math.round(11.5 * Math.max(0.9, scene.k * 2))); weight: 650 }
                    }

                    Row {
                        anchors { right: parent.right; rightMargin: 10; verticalCenter: parent.verticalCenter }
                        spacing: 5
                        Repeater {
                            model: 3
                            Rectangle {
                                required property int index
                                width: 7; height: 7; radius: 3.5
                                color: index === 2 ? (scene.pal.accent || Theme.red) : Theme.fade(scene.pal.muted || "#666666", 0.45)
                            }
                        }
                    }

                    Rectangle {
                        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
                        height: 1
                        color: Theme.fade(scene.pal.line || scene.pal.text || "#888888", 0.25)
                    }
                }

                // Real body: sidebar + content with card and toggle + buttons
                Item {
                    anchors {
                        left: parent.left; right: parent.right
                        top: winBar.bottom; bottom: parent.bottom
                        margins: 8
                    }
                    readonly property real sideW: Math.max(66, Math.round(width * 0.29))

                    // Sidebar column with fixed-height rows (22 px) and icon, pinned to top (never stretched or clipped)
                    Rectangle {
                        id: winSide
                        width: parent.sideW; height: parent.height
                        radius: Math.min(10, Math.max(0, Math.round(scene.uiRadius * 0.45)))
                        color: Theme.fade(scene.pal.raised || "#ffffff", 0.72)
                        border { width: 1; color: Theme.fade(scene.pal.line || scene.pal.text || "#888888", 0.16) }

                        Column {
                            id: sideCol
                            anchors { left: parent.left; right: parent.right; top: parent.top; margins: 4 }
                            spacing: 2
                            readonly property int maxRows: Math.max(1, Math.floor((winSide.height - 8 + 2) / 24))
                            Repeater {
                                model: [
                                    { label: qsTr("Home"), ic: "home", active: false },
                                    { label: qsTr("Network"), ic: "wifi", active: false },
                                    { label: qsTr("Look & feel"), ic: "palette", active: true },
                                    { label: qsTr("Sound"), ic: "speaker", active: false },
                                    { label: qsTr("Battery"), ic: "battery", active: false }
                                ]
                                Rectangle {
                                    id: sRow
                                    required property var modelData
                                    required property int index
                                    visible: index < sideCol.maxRows
                                    width: parent.width
                                    height: visible ? 22 : 0
                                    radius: Math.min(7, Math.max(0, Math.round(scene.uiRadius * 0.3)))
                                    color: modelData.active ? Theme.fade(scene.pal.accent || Theme.red, scene.darkMode ? 0.26 : 0.16) : "transparent"
                                    Row {
                                        anchors { left: parent.left; right: parent.right; leftMargin: 6; rightMargin: 4; verticalCenter: parent.verticalCenter }
                                        spacing: 5
                                        VIcon {
                                            anchors.verticalCenter: parent.verticalCenter
                                            name: sRow.modelData.ic; size: 10
                                            color: sRow.modelData.active ? scene.accentLink : (scene.pal.muted || "#5f5f5f")
                                        }
                                        Text {
                                            width: Math.max(16, parent.width - 15)
                                            anchors.verticalCenter: parent.verticalCenter
                                            text: sRow.modelData.label
                                            elide: Text.ElideRight
                                            color: sRow.modelData.active ? scene.accentLink : (scene.pal.muted || "#5f5f5f")
                                            font { family: scene.fam; pixelSize: 10; weight: sRow.modelData.active ? 700 : 500 }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Right area: title, fixed-height cards pinned to top, and buttons at bottom right
                    Item {
                        id: rightPane
                        anchors { left: winSide.right; leftMargin: 8; right: parent.right; top: parent.top; bottom: parent.bottom }
                        readonly property real availH: Math.max(0, height - winContent.height - winBtns.height - 14)
                        readonly property int card1Rows: availH >= 86 ? 3 : availH >= 60 ? 2 : 1
                        readonly property real card1H: card1Rows * 26 + 8
                        readonly property bool showCard2: availH - card1H - 6 >= 42

                        Column {
                            id: winContent
                            width: parent.width
                            spacing: 2
                            Text {
                                width: parent.width; elide: Text.ElideRight
                                text: qsTr("Look & feel")
                                color: scene.pal.text || "#1b1b1b"
                                font { family: scene.fam; pixelSize: 11; weight: 700 }
                            }
                            Row {
                                width: parent.width; spacing: 6
                                Text {
                                    width: Math.min(implicitWidth, parent.width - linkTxt.implicitWidth - 6)
                                    elide: Text.ElideRight
                                    text: qsTr("Theme colors")
                                    color: scene.pal.muted || "#5f5f5f"
                                    font { family: scene.fam; pixelSize: 10 }
                                }
                                Text {
                                    id: linkTxt
                                    text: qsTr("See more")
                                    color: scene.accentLink
                                    font { family: scene.fam; pixelSize: 10; weight: 650 }
                                }
                            }
                        }

                        // Card 1: fixed 26 px rows pinned to top (never stretched)
                        Rectangle {
                            id: card1
                            anchors { left: parent.left; right: parent.right; top: winContent.bottom; topMargin: 6 }
                            height: rightPane.card1H
                            radius: Math.min(10, Math.max(0, Math.round(scene.uiRadius * 0.45)))
                            color: scene.pal.raised || "#ffffff"
                            border { width: 1; color: Theme.fade(scene.pal.line || scene.pal.text || "#888888", 0.22) }

                            Column {
                                anchors { left: parent.left; right: parent.right; top: parent.top; leftMargin: 8; rightMargin: 8; topMargin: 4 }
                                Item {
                                    width: parent.width; height: 26
                                    Text {
                                        anchors { left: parent.left; right: miniSw.left; rightMargin: 4; verticalCenter: parent.verticalCenter }
                                        elide: Text.ElideRight
                                        text: qsTr("Dark mode")
                                        color: scene.pal.text || "#1b1b1b"
                                        font { family: scene.fam; pixelSize: 10; weight: 580 }
                                    }
                                    Rectangle {
                                        id: miniSw
                                        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                                        width: 24; height: 13; radius: 6.5
                                        color: scene.pal.accent || Theme.red
                                        Rectangle {
                                            anchors { right: parent.right; rightMargin: 2; verticalCenter: parent.verticalCenter }
                                            width: 9; height: 9; radius: 4.5
                                            color: scene.pal.onAccent || "#ffffff"
                                        }
                                    }
                                }
                                Item {
                                    visible: rightPane.card1Rows >= 2
                                    width: parent.width; height: visible ? 26 : 0
                                    Text {
                                        anchors { left: parent.left; right: brBar.left; rightMargin: 8; verticalCenter: parent.verticalCenter }
                                        elide: Text.ElideRight
                                        text: qsTr("Brightness")
                                        color: scene.pal.text || "#1b1b1b"
                                        font { family: scene.fam; pixelSize: 10; weight: 580 }
                                    }
                                    Rectangle {
                                        id: brBar
                                        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                                        width: 58; height: 5; radius: 2.5
                                        color: Theme.fade(scene.pal.text || "#1b1b1b", 0.14)
                                        Rectangle {
                                            width: Math.round(parent.width * 0.7); height: parent.height; radius: parent.radius
                                            color: scene.pal.accent || Theme.red
                                        }
                                    }
                                }
                                Item {
                                    visible: rightPane.card1Rows >= 3
                                    width: parent.width; height: visible ? 26 : 0
                                    Text {
                                        anchors { left: parent.left; right: fVal.left; rightMargin: 6; verticalCenter: parent.verticalCenter }
                                        elide: Text.ElideRight
                                        text: qsTr("Text size")
                                        color: scene.pal.text || "#1b1b1b"
                                        font { family: scene.fam; pixelSize: 10; weight: 580 }
                                    }
                                    Text {
                                        id: fVal
                                        anchors { right: parent.right; verticalCenter: parent.verticalCenter }
                                        text: qsTr("Normal")
                                        color: scene.pal.muted || "#5f5f5f"
                                        font { family: scene.fam; pixelSize: 10; weight: 500 }
                                    }
                                }
                            }
                        }

                        // Card 2 (only if it fits whole)
                        Rectangle {
                            visible: rightPane.showCard2
                            anchors { left: parent.left; right: parent.right; top: card1.bottom; topMargin: 6 }
                            height: 40
                            radius: Math.min(10, Math.max(0, Math.round(scene.uiRadius * 0.45)))
                            color: scene.pal.raised || "#ffffff"
                            border { width: 1; color: Theme.fade(scene.pal.line || scene.pal.text || "#888888", 0.22) }
                            Column {
                                anchors { left: parent.left; right: parent.right; leftMargin: 8; rightMargin: 8; verticalCenter: parent.verticalCenter }
                                spacing: 1
                                Text {
                                    width: parent.width; elide: Text.ElideRight
                                    text: qsTr("Updated")
                                    color: scene.pal.text || "#1b1b1b"
                                    font { family: scene.fam; pixelSize: 10; weight: 620 }
                                }
                                Text {
                                    width: parent.width; elide: Text.ElideRight
                                    text: qsTr("Everything is up to date on this device")
                                    color: scene.pal.muted || "#5f5f5f"
                                    font { family: scene.fam; pixelSize: 9 }
                                }
                            }
                        }

                        // Two buttons at the bottom
                        Row {
                            id: winBtns
                            anchors { right: parent.right; bottom: parent.bottom }
                            spacing: 6
                            Rectangle {
                                height: 20
                                width: Math.min(82, btnSoftTxt.implicitWidth + 14)
                                radius: Math.min(10, Math.max(0, Math.round(scene.uiRadius * 0.45)))
                                color: Theme.fade(scene.pal.text || "#1b1b1b", 0.09)
                                Text {
                                    id: btnSoftTxt
                                    anchors.centerIn: parent
                                    text: qsTr("Cancel")
                                    color: scene.pal.text || "#1b1b1b"
                                    font { family: scene.fam; pixelSize: 10; weight: 580 }
                                }
                            }
                            Rectangle {
                                height: 20
                                width: Math.min(82, btnAccTxt.implicitWidth + 14)
                                radius: Math.min(10, Math.max(0, Math.round(scene.uiRadius * 0.45)))
                                color: scene.pal.accent || Theme.red
                                Text {
                                    id: btnAccTxt
                                    anchors.centerIn: parent
                                    text: qsTr("Accept")
                                    color: scene.pal.onAccent || "#ffffff"
                                    font { family: scene.fam; pixelSize: 10; weight: 650 }
                                }
                            }
                        }
                    }
                }

                // Full border around all four corners
                Rectangle {
                    anchors.fill: parent
                    radius: winBody.radius
                    color: "transparent"
                    border { width: scene.winBorderW; color: scene.winBorderC }
                }
            }
        }
    }

    Repeater {
        model: scene.studio ? 0 : scene.widgets.length
        Item {
            id: one
            required property int index
            readonly property var w: scene.widgets[index] || ({ use: "", width: 1, height: 1 })
            readonly property var info: scene.infoOf(w.use)
            readonly property bool sel: scene.chosen === w.use
            readonly property point at: scene.spot(w)
            x: at.x; y: at.y; width: w.width * scene.k; height: w.height * scene.k
            Rectangle {
                anchors.fill: parent; anchors.margins: -3
                radius: scene.square ? 0 : 10
                color: pic.visible ? "transparent" : Theme.fade(scene.pal.raised || "#ffffff", 0.82)
                border.width: one.sel || over.containsMouse ? 2 : 0
                border.color: one.sel ? Theme.red : Theme.fade(Theme.red, 0.5)
            }
            Image {
                id: pic
                anchors.fill: parent
                source: one.info && one.info.preview ? one.info.preview : ""
                visible: status === Image.Ready
                fillMode: Image.PreserveAspectFit
                sourceSize.width: 480
                asynchronous: true; smooth: true; mipmap: true
            }
            VIcon { anchors.centerIn: parent; visible: !pic.visible; name: one.info ? one.info.icon : "window"; size: Math.max(10, Math.min(24, parent.height * 0.6)); color: scene.pal.text || "#07262f" }
            MouseArea { id: over; anchors.fill: parent; enabled: scene.live; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: scene.picked(one.w.use) }
        }
    }
    Rectangle { anchors.fill: parent; radius: 20; color: "transparent"; border.width: 1; border.color: Theme.creamA(0.12) }
}
