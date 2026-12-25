.pragma library

// Public holidays, worked out for any year without the Internet. A country is its two letters: "CO", "MX"…
// Each one is written with the rule of its law, because many of them move to a Monday.

const COUNTRIES = ["CO", "MX", "ES", "AR", "CL", "PE", "EC", "US"];
function known(code) { return COUNTRIES.includes(code); }
function name(code) {
    return { AR: qsTr("Argentina"), CL: qsTr("Chile"), CO: qsTr("Colombia"), EC: qsTr("Ecuador"), ES: qsTr("Spain"), MX: qsTr("Mexico"), PE: qsTr("Peru"), US: qsTr("United States") }[code] || "";
}

// "America/Bogota", or a path that ends in it → "CO"; "" if there are no holidays for that place
function ofZone(path) {
    const z = String(path || "").trim().replace(/^.*zoneinfo\//, "").replace(/^:/, "");
    if (/^America\/(Argentina\/|Buenos_Aires|Cordoba|Mendoza|Rosario)/.test(z)) return "AR";
    if (/^(America\/(Santiago|Punta_Arenas|Coyhaique)|Pacific\/Easter|Chile\/)/.test(z)) return "CL";
    if (z === "America/Bogota") return "CO";
    if (z === "America/Guayaquil" || z === "Pacific/Galapagos") return "EC";
    if (z === "Europe/Madrid" || z === "Atlantic/Canary" || z === "Africa/Ceuta") return "ES";
    if (/^(America\/(Mexico_City|Cancun|Merida|Monterrey|Matamoros|Mazatlan|Chihuahua|Ojinaga|Hermosillo|Tijuana|Ensenada|Bahia_Banderas|Ciudad_Juarez)|Mexico\/)/.test(z)) return "MX";
    if (z === "America/Lima") return "PE";
    if (/^(America\/(New_York|Chicago|Denver|Los_Angeles|Phoenix|Anchorage|Juneau|Sitka|Nome|Adak|Detroit|Boise|Menominee|Indiana\/|Kentucky\/|North_Dakota\/)|Pacific\/Honolulu|US\/)/.test(z)) return "US";
    return "";
}
function ofLanguage(locale) { const m = String(locale || "").match(/^[a-z]+_([A-Z]{2})/); return m && known(m[1]) ? m[1] : ""; }

function key(d) { return d.getFullYear() + "-" + String(d.getMonth() + 1).padStart(2, "0") + "-" + String(d.getDate()).padStart(2, "0"); }
function later(d, n) { return new Date(d.getFullYear(), d.getMonth(), d.getDate() + n); }
function easter(y) {
    const a = y % 19, b = Math.floor(y / 100), c = y % 100, d = Math.floor(b / 4), e = b % 4, f = Math.floor((b + 8) / 25);
    const g = Math.floor((b - f + 1) / 3), h = (19 * a + b - d - g + 15) % 30, i = Math.floor(c / 4), k = c % 4;
    const l = (32 + 2 * e + 2 * i - h - k) % 7, m = Math.floor((a + 11 * h + 22 * l) / 451), n = h + l - 7 * m + 114;
    return new Date(y, Math.floor(n / 31) - 1, n % 31 + 1);
}
// the nth weekday (0, Sunday) of a month; the last one with n = 0
function nth(y, month, weekday, n) {
    if (!n) { const end = new Date(y, month, 0); return later(end, -((end.getDay() - weekday + 7) % 7)); }
    const first = new Date(y, month - 1, 1);
    return later(first, (weekday - first.getDay() + 7) % 7 + (n - 1) * 7);
}
// How each country moves a holiday, by the day of the week it falls on (Sunday first): days to add
const MOVES = {
    CO: [1, 0, 6, 5, 4, 3, 2],          // to the next Monday
    AR: [0, 0, -1, -2, 4, 3, 0],        // to the closest Monday, weekends stay
    CL: [0, 0, -1, -2, -3, 3, 0],
    EC: [1, 0, -1, 2, 1, 0, -1]         // to the closest Monday or Friday
};

// { "2026-12-25": "Christmas Day", … }
function year(y, code) {
    const out = {}, e = easter(y);
    const put = (d, words) => { const k = key(d); out[k] = out[k] && out[k] !== words ? out[k] + " · " + words : words; };
    const on = (month, day, words) => put(new Date(y, month - 1, day), words);
    const from = (days, words) => put(later(e, days), words);
    const moved = (month, day, words) => { const d = new Date(y, month - 1, day); put(later(d, MOVES[code][d.getDay()]), words); };
    const weekday = (month, day) => new Date(y, month - 1, day).getDay();
    if (!known(code)) return out;
    on(1, 1, qsTr("New Year's Day"));
    if (code !== "US" && code !== "MX") from(-2, qsTr("Good Friday"));
    if (code !== "US" && code !== "EC") on(5, 1, qsTr("Labor Day"));
    if (code === "AR") {
        from(-48, qsTr("Carnival")); from(-47, qsTr("Carnival"));
        on(3, 24, qsTr("Day of Remembrance for Truth and Justice"));
        on(4, 2, qsTr("Malvinas Veterans' Day"));
        on(5, 25, qsTr("May Revolution"));
        moved(6, 17, qsTr("In memory of General Güemes"));
        on(6, 20, qsTr("Flag Day, in memory of General Belgrano"));
        on(7, 9, qsTr("Independence Day"));
        moved(8, 17, qsTr("In memory of General San Martín"));
        moved(10, 12, qsTr("Day of Respect for Cultural Diversity"));
        moved(11, 20, qsTr("National Sovereignty Day"));
        on(12, 8, qsTr("Immaculate Conception"));
    } else if (code === "CL") {
        if (weekday(1, 2) === 1) on(1, 2, qsTr("New Year's Day"));
        from(-1, qsTr("Holy Saturday"));
        on(5, 21, qsTr("Navy Day"));
        on(6, y % 4 < 2 ? 20 : 21, qsTr("Indigenous Peoples' Day"));       // the winter solstice
        moved(6, 29, qsTr("Saint Peter and Saint Paul"));
        on(7, 16, qsTr("Our Lady of Mount Carmel"));
        on(8, 15, qsTr("Assumption of Mary"));
        if ([1, 5].includes(weekday(9, 17))) on(9, 17, qsTr("National holidays"));
        on(9, 18, qsTr("National Independence"));
        on(9, 19, qsTr("Army Day"));
        if (weekday(9, 20) === 5) on(9, 20, qsTr("National holidays"));
        moved(10, 12, qsTr("Meeting of Two Worlds"));
        put(new Date(y, 9, 31 + ({ 2: -4, 3: 2 }[weekday(10, 31)] || 0)), qsTr("Day of the Evangelical Churches"));
        on(11, 1, qsTr("All Saints' Day"));
        on(12, 8, qsTr("Immaculate Conception"));
    } else if (code === "CO") {
        moved(1, 6, qsTr("Epiphany"));
        moved(3, 19, qsTr("Saint Joseph's Day"));
        from(-3, qsTr("Maundy Thursday"));
        from(43, qsTr("Ascension of Jesus"));
        from(64, qsTr("Corpus Christi"));
        from(71, qsTr("Sacred Heart"));
        moved(6, 29, qsTr("Saint Peter and Saint Paul"));
        on(7, 20, qsTr("Independence Day"));
        on(8, 7, qsTr("Battle of Boyacá"));
        moved(8, 15, qsTr("Assumption of Mary"));
        moved(10, 12, qsTr("Columbus Day", "Colombia"));
        moved(11, 1, qsTr("All Saints' Day"));
        moved(11, 11, qsTr("Independence of Cartagena"));
        on(12, 8, qsTr("Immaculate Conception"));
    } else if (code === "EC") {
        from(-48, qsTr("Carnival")); from(-47, qsTr("Carnival"));
        moved(5, 1, qsTr("Labor Day"));
        moved(5, 24, qsTr("Battle of Pichincha"));
        moved(8, 10, qsTr("First Cry of Independence"));
        moved(10, 9, qsTr("Independence of Guayaquil"));
        on(11, 2, qsTr("Day of the Dead"));
        on(11, 3, qsTr("Independence of Cuenca"));
    } else if (code === "ES") {
        on(1, 6, qsTr("Epiphany", "Spain"));
        on(8, 15, qsTr("Assumption of Mary"));
        on(10, 12, qsTr("National Day of Spain"));
        on(11, 1, qsTr("All Saints' Day"));
        on(12, 6, qsTr("Constitution Day"));
        on(12, 8, qsTr("Immaculate Conception"));
    } else if (code === "MX") {
        put(nth(y, 2, 1, 1), qsTr("Constitution Day"));
        put(nth(y, 3, 1, 3), qsTr("Benito Juárez's Birthday"));
        on(9, 16, qsTr("Independence Day"));
        if (y >= 2024 && (y - 2024) % 6 === 0) on(10, 1, qsTr("Change of the federal government"));
        put(nth(y, 11, 1, 3), qsTr("Mexican Revolution"));
    } else if (code === "PE") {
        from(-3, qsTr("Maundy Thursday"));
        on(6, 7, qsTr("Battle of Arica and Flag Day"));
        on(6, 29, qsTr("Saint Peter and Saint Paul"));
        on(7, 23, qsTr("Air Force Day"));
        on(7, 28, qsTr("Independence Day")); on(7, 29, qsTr("National holidays"));
        on(8, 6, qsTr("Battle of Junín"));
        on(8, 30, qsTr("Saint Rose of Lima"));
        on(10, 8, qsTr("Battle of Angamos"));
        on(11, 1, qsTr("All Saints' Day"));
        on(12, 8, qsTr("Immaculate Conception"));
        on(12, 9, qsTr("Battle of Ayacucho"));
    } else if (code === "US") {
        put(nth(y, 1, 1, 3), qsTr("Martin Luther King Jr. Day"));
        put(nth(y, 2, 1, 3), qsTr("Presidents' Day"));
        put(nth(y, 5, 1, 0), qsTr("Memorial Day"));
        on(6, 19, qsTr("Juneteenth"));
        on(7, 4, qsTr("Independence Day"));
        put(nth(y, 9, 1, 1), qsTr("Labor Day"));
        put(nth(y, 10, 1, 2), qsTr("Columbus Day"));
        on(11, 11, qsTr("Veterans Day"));
        put(nth(y, 11, 4, 4), qsTr("Thanksgiving"));
    }
    on(12, 25, qsTr("Christmas Day"));
    return out;
}
