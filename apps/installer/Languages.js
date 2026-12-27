.pragma library
// The languages by the name they give themselves, the country they take when the person's own is not on the list, and their usual keyboard.
// untranslated: from here, each in its own
const all = {
    en: ["English", "English", "US", "us"], es: ["Español", "Spanish", "ES", "es"], fr: ["Français", "French", "FR", "fr"], de: ["Deutsch", "German", "DE", "de"],
    it: ["Italiano", "Italian", "IT", "it"], pt: ["Português", "Portuguese", "BR", "br"], ja: ["日本語", "Japanese", "JP", "jp"], ko: ["한국어", "Korean", "KR", "kr"],
    "zh-CN": ["简体中文", "Chinese Simplified", "CN", "cn"], "zh-TW": ["繁體中文", "Chinese Traditional", "TW", "tw"],
    bg: ["Български", "Bulgarian", "BG", "bg"], ca: ["Català", "Catalan", "ES", "es"], cs: ["Čeština", "Czech", "CZ", "cz"],
    da: ["Dansk", "Danish", "DK", "dk"], el: ["Ελληνικά", "Greek", "GR", "gr"], et: ["Eesti", "Estonian", "EE", "ee"], eu: ["Euskara", "Basque", "ES", "es"],
    fi: ["Suomi", "Finnish", "FI", "fi"], gl: ["Galego", "Galician", "ES", "es"], hi: ["हिन्दी", "Hindi", "IN", "in"],
    hr: ["Hrvatski", "Croatian", "HR", "hr"], hu: ["Magyar", "Hungarian", "HU", "hu"], id: ["Bahasa Indonesia", "Indonesian", "ID", "us"],
    lt: ["Lietuvių", "Lithuanian", "LT", "lt"], lv: ["Latviešu", "Latvian", "LV", "lv"], nb: ["Norsk bokmål", "Norwegian", "NO", "no"], nl: ["Nederlands", "Dutch", "NL", "us"],
    pl: ["Polski", "Polish", "PL", "pl"], ro: ["Română", "Romanian", "RO", "ro"], ru: ["Русский", "Russian", "RU", "ru"], sk: ["Slovenčina", "Slovak", "SK", "sk"],
    sl: ["Slovenščina", "Slovenian", "SI", "si"], sr: ["Српски", "Serbian", "RS", "rs"], sv: ["Svenska", "Swedish", "SE", "se"], th: ["ไทย", "Thai", "TH", "th"],
    tr: ["Türkçe", "Turkish", "TR", "tr"], uk: ["Українська", "Ukrainian", "UA", "ua"], vi: ["Tiếng Việt", "Vietnamese", "VN", "us"]
}
// How each one says hello
const hellos = { en: "Hello!", es: "¡Hola!", fr: "Bonjour !", de: "Hallo!", it: "Ciao!", pt: "Olá!", ja: "こんにちは", ko: "안녕하세요", "zh-CN": "你好", "zh-TW": "你好", bg: "Здравей!", ca: "Hola!", cs: "Ahoj!", da: "Hej!", el: "Γεια!", et: "Tere!", eu: "Kaixo!", fi: "Hei!", gl: "Ola!", hi: "नमस्ते",
    hr: "Bok!", hu: "Szia!", id: "Halo!", lt: "Labas!", lv: "Sveiki!", nb: "Hei!", nl: "Hallo!", pl: "Cześć!", ro: "Salut!", ru: "Привет!", sk: "Ahoj!", sl: "Živjo!", sr: "Здраво!", sv: "Hej!", th: "สวัสดี", tr: "Merhaba!", uk: "Привіт!", vi: "Xin chào!" };
// untranslated: to here
function name(id) { return all[id] ? all[id][0] : id; }
function hello(id) { return hellos[id] || hellos.en; }
function latin(id) { return all[id] ? all[id][1] : id; }
function keyboard(id) { return all[id] ? all[id][3] : "us"; }
// "es" in Peru is es_PE; "nl" in Peru, nl_NL. Among the ones the system has
function locale(id, country, formats) {
    const [base, region] = id.split("-"), own = base + "_" + (region || country), usual = base + "_" + (all[id] ? all[id][2] : "");
    return formats.includes(own) ? own : formats.includes(usual) ? usual : formats.find(f => f.startsWith(base + "_")) || "en_US";
}
// The ones NakarOS speaks first; then those only the rest of the system knows
function offered(spoken, formats) {
    const own = Object.keys(all).filter(id => spoken.includes(id));
    const rest = Object.keys(all).filter(id => !own.includes(id) && formats.some(f => id.includes("-") ? f === id.replace("-", "_") : f.startsWith(id + "_")));
    return own.map(id => ({ id: id, full: true })).concat(rest.sort((a, b) => latin(a).localeCompare(latin(b))).map(id => ({ id: id, full: false })));
}
// What the computer is set to, as one of ours: "es_PE" is "es", "zh_CN" is "zh-CN"
function own(system) { const [l, r] = system.split("_"); return all[l + "-" + r] ? l + "-" + r : all[l] ? l : "en"; }
