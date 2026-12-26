.pragma library

// Single catalog for the launcher and the 21 settings pages.

function groupList() {
    return [
        { id: "conn", label: qsTr("Connectivity") },
        { id: "media", label: qsTr("Display & sound") },
        { id: "look", label: qsTr("Look & feel") },
        { id: "devices", label: qsTr("Devices & apps") },
        { id: "machine", label: qsTr("Device & power") },
        { id: "system", label: qsTr("Security & system") }
    ];
}

function pageList() {
    return [
        { id: "startup", group: "", title: qsTr("Home"), shortTitle: qsTr("Home"), icon: "home", desc: qsTr("System overview, recent changes, and actionable alerts."), area: "startup", resettable: false },
        { id: "network", group: "conn", title: qsTr("Network & internet"), shortTitle: qsTr("Network"), icon: "wifi", desc: qsTr("Wi‑Fi, wired, VPN, and network diagnostics."), area: "network", resettable: true },
        { id: "bluetooth", group: "conn", title: qsTr("Bluetooth"), shortTitle: qsTr("Bluetooth"), icon: "bluetooth", desc: qsTr("Headphones, mice, controllers, and nearby devices."), area: "bluetooth", need: "bluetooth", resettable: true },
        { id: "screens", group: "media", title: qsTr("Displays"), shortTitle: qsTr("Displays"), icon: "desktop", desc: qsTr("Monitor layout, resolution, scaling, rotation, night light, and brightness."), area: "screens", resettable: true },
        { id: "sound", group: "media", title: qsTr("Sound"), shortTitle: qsTr("Sound"), icon: "speaker", desc: qsTr("Speakers, microphone, per-app volume, and tests."), area: "sound", resettable: true },
        { id: "themes", group: "look", title: qsTr("Themes and widgets"), shortTitle: qsTr("Themes"), icon: "grid", desc: qsTr("A look inside each theme, its widgets, and which themes show each one."), area: "appearance", resettable: false },
        { id: "mascot", group: "look", title: qsTr("Mascot"), shortTitle: qsTr("Mascot"), icon: "heart", desc: qsTr("Nako on your desktop: look, color, alerts, and breaks."), area: "mascot", resettable: true },
        { id: "appearance", group: "look", title: qsTr("Appearance"), shortTitle: qsTr("Appearance"), icon: "palette", desc: qsTr("Light and dark, wallpaper, text, cursor and effects."), area: "appearance", resettable: true },
        { id: "desktop", group: "look", title: qsTr("Desktop & bar"), shortTitle: qsTr("Desktop"), icon: "sliders", desc: qsTr("Top bar, dock and what each area does."), area: "desktop", resettable: true },
        { id: "windows", group: "look", title: qsTr("Windows & desktops"), shortTitle: qsTr("Windows"), icon: "window", desc: qsTr("Window tiling, hot corners, and virtual desktops."), area: "windows", resettable: true },
        { id: "notifications", group: "look", title: qsTr("Notifications"), shortTitle: qsTr("Alerts"), icon: "bell", desc: qsTr("Do not disturb schedule and per-app notifications."), area: "notifications", resettable: true },
        { id: "input", group: "devices", title: qsTr("Mouse, touchpad & keyboard"), shortTitle: qsTr("Input"), icon: "keyboard", desc: qsTr("Keyboard layouts, repeat rate, mouse, touchpad, and tablet."), area: "input", resettable: true },
        { id: "shortcuts", group: "devices", title: qsTr("Keyboard shortcuts"), shortTitle: qsTr("Shortcuts"), icon: "bolt", desc: qsTr("Search by keypress, resolve conflicts, and create custom shortcuts."), area: "shortcuts", resettable: true },
        { id: "apps", group: "devices", title: qsTr("Applications"), shortTitle: qsTr("Apps"), icon: "folder", desc: qsTr("Default apps, startup programs, permissions, and uninstalling."), area: "apps", resettable: true },
        { id: "power", group: "machine", title: qsTr("Battery & power"), shortTitle: qsTr("Power"), icon: "battery", desc: qsTr("Power usage, lid action, battery care, and daily history."), area: "power", resettable: true },
        { id: "storage", group: "machine", title: qsTr("Storage"), shortTitle: qsTr("Space"), icon: "drive", desc: qsTr("Disk usage, safe cleanup, and drive health."), area: "space", resettable: false },
        { id: "printers", group: "devices", title: qsTr("Printers"), shortTitle: qsTr("Printers"), icon: "printer", desc: qsTr("Installed printers, print queue, and test page."), area: "printers", resettable: false },
        { id: "datetime", group: "machine", title: qsTr("Date, time & language"), shortTitle: qsTr("Time & language"), icon: "clock", desc: qsTr("Time zone, clock format, system language, and regional formats."), area: "datetime", resettable: true },
        { id: "account", group: "machine", title: qsTr("Accounts"), shortTitle: qsTr("Accounts"), icon: "people", desc: qsTr("Photo, display name, password, fingerprint, and other users."), area: "account", resettable: false },
        { id: "privacy", group: "system", title: qsTr("Privacy"), shortTitle: qsTr("Privacy"), icon: "lock", desc: qsTr("See what uses your camera, mic, or location, and manage recent files."), area: "privacy", resettable: true },
        { id: "accessibility", group: "system", title: qsTr("Accessibility"), shortTitle: qsTr("Accessibility"), icon: "eye", desc: qsTr("Zoom, large text, slow keys, screen reader, and reduced motion."), area: "accessibility", resettable: true },
        { id: "system", group: "system", title: qsTr("Updates"), shortTitle: qsTr("Updates"), icon: "refresh", desc: qsTr("System versions, what changed between them, and safe rollback."), area: "system", resettable: false },
        { id: "about", group: "system", title: qsTr("About & diagnostics"), shortTitle: qsTr("About"), icon: "info", desc: qsTr("Device details and a privacy-safe diagnostic report."), area: "diagnostic", resettable: false }
    ];
}

// untranslated: from here
var aliases = {
    home: "startup",
    start: "startup",
    wifi: "network:wifi",
    internet: "network:diagnostic",
    vpn: "network:vpn",
    dns: "network:dns",
    proxy: "network:proxy",
    airplane: "network:airplane",
    bt: "bluetooth",
    screen: "screens",
    monitors: "screens:monitors",
    brightness: "screens:brightness",
    night: "screens:lighting",
    audio: "sound",
    volume: "sound:outputs",
    microphone: "sound:inputs",
    theme: "themes",
    background: "appearance:background",
    cursor: "appearance:cursor",
    screensaver: "appearance:lock",
    bar: "desktop:bar",
    dock: "desktop:dock",
    widgets: "themes:widgets",
    nako: "mascot",
    crab: "mascot",
    rests: "mascot:notices",
    reminders: "mascot:notices",
    mosaic: "windows:mosaic",
    corners: "windows:corners",
    desktops: "windows:desktops",
    notices: "notifications",
    keyboard: "input:keyboard",
    mouse: "input:mouse",
    touchpad: "input:touchpad",
    apps: "apps",
    flatpak: "apps:flatpak",
    battery: "power:battery",
    space: "storage",
    disks: "storage:disks",
    cleanup: "storage:cleanup",
    printer: "printers",
    language: "datetime:language",
    date: "datetime:clock",
    accounts: "account",
    user: "account",
    password: "account:password",
    fingerprint: "account:fingerprint",
    lock: "privacy:lock",
    magnifier: "accessibility:vision",
    updates: "system:versions",
    versions: "system:versions",
    nixos: "system:versions",
    machine: "about:machine",
    diagnostic: "about:diagnostic",
    // In Spanish
    avion: "network:airplane",
    pantalla: "screens",
    monitores: "screens:monitors",
    brillo: "screens:brightness",
    noche: "screens:lighting",
    volumen: "sound:outputs",
    microfono: "sound:inputs",
    tema: "themes",
    fondo: "appearance:background",
    barra: "desktop:bar",
    cangrejo: "mascot",
    descansos: "mascot:notices",
    recordatorios: "mascot:notices",
    mosaico: "windows:mosaic",
    esquinas: "windows:corners",
    escritorios: "windows:desktops",
    avisos: "notifications",
    teclado: "input:keyboard",
    raton: "input:mouse",
    aplicaciones: "apps",
    bateria: "power:battery",
    espacio: "storage",
    discos: "storage:disks",
    limpieza: "storage:cleanup",
    impresora: "printers",
    idioma: "datetime:language",
    fecha: "datetime:clock",
    cuentas: "account",
    usuario: "account",
    clave: "account:password",
    contrasena: "account:password",
    huella: "account:fingerprint",
    bloqueo: "privacy:lock",
    lupa: "accessibility:vision",
    actualizaciones: "system:versions",
    versiones: "system:versions",
    equipo: "about:machine",
    diagnostico: "about:diagnostic",
    red: "network",
    bluetooth: "bluetooth",
    pantallas: "screens",
    sonido: "sound",
    temas: "themes",
    mascota: "mascot",
    apariencia: "appearance",
    escritorio: "desktop",
    ventanas: "windows",
    notificaciones: "notifications",
    entrada: "input",
    atajos: "shortcuts",
    energia: "power",
    almacenamiento: "storage",
    impresoras: "printers",
    hora: "datetime",
    cuenta: "account",
    privacidad: "privacy",
    accesibilidad: "accessibility",
    sistema: "system",
    acerca: "about"
};
// untranslated: to here

function visible(page, hw) {
    if (!page) return false;
    if (!page.need) return true;
    if (!hw) return true;
    return hw[page.need] !== false;
}

function visibleList(hw) {
    return pageList().filter(function(p) { return visible(p, hw); });
}

function byId(id) {
    var list = pageList();
    for (var i = 0; i < list.length; i++) {
        if (list[i].id === id) return list[i];
    }
    return list[0];
}

function displayTitle(page, hw) {
    if (!page) return qsTr("Settings");
    if (page.id === "power" && hw && hw.battery === false) return qsTr("Power");
    return page.title;
}

function parseTarget(raw) {
    var list = pageList();
    var s = String(raw || "").trim().toLowerCase();
    if (!s) return { page: "startup", anchor: "" };
    if (aliases[s]) s = aliases[s];
    var parts = s.split(":");
    var p = parts[0];
    var a = parts.slice(1).join(":");
    if (aliases[p]) {
        var mapped = aliases[p].split(":");
        p = mapped[0];
        if (!a && mapped.length > 1) a = mapped[1];
    }
    var found = null;
    for (var i = 0; i < list.length; i++) {
        if (list[i].id === p) { found = list[i]; break; }
    }
    if (!found) return { page: "startup", anchor: "" };
    return { page: found.id, anchor: a };
}

function groupForPage(pageId) {
    if (pageId === "startup") return "home";
    if (pageId === "network" || pageId === "bluetooth") return "conn";
    if (pageId === "screens" || pageId === "sound") return "media";
    if (pageId === "themes") return "themes";
    if (pageId === "mascot") return "mascot";
    if (pageId === "appearance" || pageId === "desktop" || pageId === "windows" || pageId === "notifications") return "look";
    if (pageId === "input" || pageId === "shortcuts") return "input";
    if (pageId === "apps" || pageId === "power" || pageId === "storage" || pageId === "printers") return "appsPower";
    return "system";
}
