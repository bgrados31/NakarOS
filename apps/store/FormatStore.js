.pragma library
// Formatting helpers for the Store (no invented stats: if a value is missing, it is omitted).

function human(bytes) {
    if (!bytes || bytes <= 0) return "";
    const u = ["B", "KB", "MB", "GB", "TB"];
    let i = 0, v = bytes;
    while (v >= 1024 && i < u.length - 1) { v /= 1024; i++; }
    return (i ? v.toFixed(1).replace(".", Qt.locale().decimalPoint) : Math.round(v)) + " " + u[i];
}

function speed(bps) {
    if (!bps || bps <= 0) return "";
    return human(bps) + "/s";
}

function eta(sec) {
    if (!sec || sec <= 0) return "";
    if (sec < 60) return qsTr("%1 s left").arg(Math.round(sec));
    const m = Math.floor(sec / 60), s = Math.round(sec % 60);
    if (m < 60) return s >= 10 ? qsTr("%1 min %2 s left").arg(m).arg(s) : qsTr("%1 min left").arg(m);
    return qsTr("%1 h %2 min left").arg(Math.floor(m / 60)).arg(m % 60);
}

function shortNum(n) {
    if (!n || n <= 0) return "";
    if (n >= 1000000) return qsTr("%1M").arg((n / 1000000).toFixed(1).replace(".", Qt.locale().decimalPoint));
    if (n >= 1000) return qsTr("%1K").arg((n / 1000).toFixed(n >= 10000 ? 0 : 1).replace(".", Qt.locale().decimalPoint));
    return String(n);
}

function dateShort(secs) {
    if (!secs || secs <= 0) return "";
    const d = new Date(secs * 1000);
    const dd = ("0" + d.getDate()).slice(-2);
    const mm = ("0" + (d.getMonth() + 1)).slice(-2);
    return dd + "/" + mm + "/" + d.getFullYear();
}

function textUsage(app) {
    if (!app) return "";
    if (app.lastUsage > 0) {
        const d = app.daysUnused;
        if (d === 0) return qsTr("Used today");
        if (d === 1) return qsTr("Used yesterday");
        if (d < 30) return qsTr("Used %1 days ago").arg(d);
        return qsTr("Unused for %1 days").arg(d);
    }
    if (app.unused && app.daysUnused !== null && app.daysUnused !== undefined) {
        return qsTr("No recorded use (%1 days)").arg(app.daysUnused);
    }
    return app.installedIn > 0 ? qsTr("Installed on %1").arg(dateShort(app.installedIn)) : "";
}

function opVerb(op) {
    return ({
        install: qsTr("Installing"),
        remove: qsTr("Uninstalling"),
        update: qsTr("Updating"),
        update_all: qsTr("Updating"),
        back: qsTr("Switching version"),
        repair: qsTr("Repairing"),
        file_install: qsTr("Installing file"),
        file_remove: qsTr("Removing"),
        synchronize: qsTr("Updating catalog")
    })[op] || qsTr("Working");
}

function opDone(op) {
    return ({
        install: qsTr("Installed"),
        remove: qsTr("Uninstalled"),
        update: qsTr("Updated"),
        update_all: qsTr("All updated"),
        back: qsTr("Version restored"),
        repair: qsTr("Repair finished"),
        file_install: qsTr("File installed"),
        file_remove: qsTr("App removed"),
        synchronize: qsTr("Catalog updated")
    })[op] || qsTr("Done");
}

function originLabel(origin) {
    if (!origin) return "Flathub"; // untranslated
    if (origin === "flathub") return "Flathub"; // untranslated
    if (origin === "nix") return qsTr("Nix (your profile)");
    if (origin === "system") return qsTr("Included with NakarOS");
    if (origin === "file") return qsTr("From file");
    return origin;
}

function shortLicense(lic) {
    if (!lic) return "";
    if (lic.indexOf("LicenseRef-proprietary") === 0 || lic.toLowerCase() === "unfree") return qsTr("Proprietary (non-free)");
    const all = lic.split(/ (?:AND|OR) /);        // "GPL-3.0+ AND LGPL-3.0+": the first one, and noting there are more
    return all.length > 1 ? qsTr("%1 and others").arg(all[0].replace(/[()]/g, "")) : lic;
}

// Per-category palette for tactical face cards, derived from Theme without hardcoded off-theme colors.
function tierAccent(cat, Theme) {
    switch (cat) {
    case "Game": return Theme.red;
    case "AudioVideo": return Theme.violet;
    case "Graphics": return Theme.gold;
    case "Network": return Theme.teal;
    case "Office": return Theme.mix(Theme.teal, Theme.cream, 0.2);
    case "Development": return Theme.mix(Theme.red, Theme.violet, 0.45);
    case "Education": return Theme.mix(Theme.gold, Theme.teal, 0.35);
    case "Science": return Theme.violet;
    default: return Theme.muted;
    }
}
