.pragma library
// The programs offered while installing: what most people look for in the first days. `id`, the one Flathub gives it; `mb`, about what is downloaded.
// untranslated: from here, names
const kinds = [
    { id: "internet", icon: "globe", list: [
        { name: "Firefox", icon: "globe", color: "#ffb199", what: "browser" },
        { id: "com.google.Chrome", name: "Chrome", icon: "globe", color: "#a9d2ff", what: "google", mb: 120 },
        { id: "com.brave.Browser", name: "Brave", icon: "globe", color: "#ffc79a", what: "noads", mb: 237 }] },
    { id: "office", icon: "sheet", list: [
        { id: "org.libreoffice.LibreOffice", name: "LibreOffice", icon: "sheet", color: "#8fd6a6", what: "office", mb: 335 },
        { id: "org.mozilla.thunderbird", name: "Thunderbird", icon: "note", color: "#8fc3f2", what: "mail", mb: 135 },
        { id: "org.onlyoffice.desktopeditors", name: "ONLYOFFICE", icon: "docs", color: "#ffb9a0", what: "likeoffice", mb: 439 },
        { id: "md.obsidian.Obsidian", name: "Obsidian", icon: "book", color: "#c5b3ff", what: "notes", mb: 238 }] },
    { id: "talk", icon: "people", list: [
        { id: "com.rtosta.zapzap", name: "WhatsApp", icon: "phone", color: "#97e6b4", what: "zapzap", mb: 146 },
        { id: "org.telegram.desktop", name: "Telegram", icon: "people", color: "#9ad4f5", what: "messages", mb: 128 },
        { id: "com.discordapp.Discord", name: "Discord", icon: "headset", color: "#b7b0ff", what: "voice", mb: 253 },
        { id: "us.zoom.Zoom", name: "Zoom", icon: "camera", color: "#9db8ff", what: "meetings", mb: 220 },
        { id: "org.signal.Signal", name: "Signal", icon: "lock", color: "#a9c4ff", what: "private", mb: 158 }] },
    { id: "media", icon: "music", list: [
        { id: "org.videolan.VLC", name: "VLC", icon: "play", color: "#ffbd80", what: "video", mb: 58 },
        { id: "com.spotify.Client", name: "Spotify", icon: "music", color: "#93e2a0", what: "music", mb: 150 },
        { id: "org.audacityteam.Audacity", name: "Audacity", icon: "mic", color: "#ffd98a", what: "sound", mb: 50 }] },
    { id: "games", icon: "gamepad", list: [
        { id: "com.valvesoftware.Steam", name: "Steam", icon: "gamepad", color: "#a9b6d9", what: "steam", mb: 36 },
        { id: "com.heroicgameslauncher.hgl", name: "Heroic", icon: "play", color: "#e7b7f0", what: "heroic", mb: 324 },
        { id: "org.prismlauncher.PrismLauncher", name: "Prism Launcher", icon: "folder", color: "#a8e0b0", what: "minecraft", mb: 42 },
        { id: "com.usebottles.bottles", name: "Bottles", icon: "store", color: "#a8d8f5", what: "windows", mb: 195 }] },
    { id: "create", icon: "brush", list: [
        { id: "org.gimp.GIMP", name: "GIMP", icon: "wand", color: "#e3c79a", what: "photos", mb: 103 },
        { id: "org.kde.krita", name: "Krita", icon: "brush", color: "#f7a9d0", what: "paint", mb: 269 },
        { id: "org.inkscape.Inkscape", name: "Inkscape", icon: "image", color: "#c4ccd4", what: "logos", mb: 99 },
        { id: "org.blender.Blender", name: "Blender", icon: "globe", color: "#ffc79a", what: "three", mb: 509 },
        { id: "org.kde.kdenlive", name: "Kdenlive", icon: "video", color: "#9fdcf0", what: "cut", mb: 110 },
        { id: "com.obsproject.Studio", name: "OBS Studio", icon: "camera", color: "#c4ccd4", what: "record", mb: 225 }] },
    { id: "code", icon: "code", list: [
        { id: "com.visualstudio.code", name: "VS Code", icon: "code", color: "#86c8ff", what: "vscode", mb: 130 },
        { id: "dev.zed.Zed", name: "Zed", icon: "code", color: "#c4ccd4", what: "zed", mb: 106 },
        { id: "io.podman_desktop.PodmanDesktop", name: "Podman Desktop", icon: "drive", color: "#c5b3ff", what: "containers", mb: 177 }] }
];
// untranslated: to here
const all = kinds.reduce((o, k) => o.concat(k.list), []);
function size(ids) { return ids.reduce((t, id) => t + ((all.find(a => a.id === id) || {}).mb || 0), 0); }
function name(id) { return (all.find(a => a.id === id) || { name: id }).name; }
