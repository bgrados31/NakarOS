//! Data models, static tables (`Languages.js`, `Shop.js`, `Zones.js`, `Ink.js`),
//! manual partitioning logic (`Share.js` + Blood), and password strength (Rust-only).
use nakar_kit::{
    blood,
    words::{fill, said, say},
};
use rune::Color;
use serde_json::Value;

pub const MIB: u64 = 1_048_576;
pub const GIB: u64 = 1_073_741_824;

// ── Ink palette (`nacre/Ink.js`) ────────────────────────────────────────────
pub mod ink {
    use rune::Color;
    pub fn foam() -> Color { Color::srgb_u8(0xEE, 0xF7, 0xF5) }
    pub fn dim() -> Color { Color::srgb_u8(0xA3, 0xC2, 0xC5) }
    pub fn deep() -> Color { Color::srgb_u8(0x07, 0x26, 0x2F) }
    pub fn night() -> Color { Color::srgb_u8(0x04, 0x17, 0x1D) }
    pub fn panel() -> Color { Color::srgb_u8(0x0C, 0x2F, 0x38) }
    pub fn red() -> Color { Color::srgb_u8(0xFF, 0x7A, 0x58) }
    pub fn bad() -> Color { Color::srgb_u8(0xFF, 0x9D, 0x86) }
    pub fn good() -> Color { Color::srgb_u8(0x7F, 0xE0, 0xD2) }
    pub fn sure() -> Color { Color::srgb_u8(0x1F, 0x9D, 0x93) }
    pub fn gold() -> Color { Color::srgb_u8(0xF7, 0xD2, 0x8A) }
    pub fn line() -> Color { Color::srgba_u8(0xD6, 0xF0, 0xF0, 0x28) }
    pub fn fill() -> Color { Color::srgba_u8(0xAA, 0xDC, 0xDE, 0x1C) }
    pub fn over() -> Color { Color::srgba_u8(0xBE, 0xE8, 0xE8, 0x30) }

    pub const TINTS: &[(&str, [u8; 3], [f32; 3])] = &[
        // untranslated: from here
        ("coral", [0xFF, 0x6B, 0x4A], [1.0, 0.420, 0.290]),
        ("pearl", [0xF2, 0xED, 0xE6], [0.949, 0.929, 0.902]),
        ("mint", [0x4F, 0xC9, 0xA8], [0.310, 0.788, 0.659]),
        ("lilac", [0xA8, 0x8B, 0xF0], [0.659, 0.545, 0.941]),
        ("honey", [0xF3, 0xB1, 0x3C], [0.953, 0.694, 0.235]),
        // untranslated: to here
    ];

    pub fn tint_color(id: &str) -> Color {
        let rgb = TINTS.iter().find(|t| t.0 == id).map_or(TINTS[0].1, |t| t.1);
        Color::srgb_u8(rgb[0], rgb[1], rgb[2])
    }

    pub fn tint_rgb(id: &str) -> [f32; 3] {
        TINTS.iter().find(|t| t.0 == id).map_or(TINTS[0].2, |t| t.2)
    }
}

pub fn tint_label(id: &str) -> String {
    match id {
        "coral" => say("Coral"), // untranslated
        "pearl" => say("Pearl"),
        "mint" => say("Mint"),
        "lilac" => say("Lilac"),
        "honey" => say("Honey"),
        _ => say("Coral"), // untranslated
    }
}

// ── Languages (`Languages.js`) ──────────────────────────────────────────────
// (code, native_name, english_name, default_country, default_keyboard, hello)
// untranslated: from here, each in its own language
pub const LANGUAGES: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("en", "English", "English", "US", "us", "Hello!"),
    ("es", "Español", "Spanish", "ES", "es", "¡Hola!"),
    ("fr", "Français", "French", "FR", "fr", "Bonjour !"),
    ("de", "Deutsch", "German", "DE", "de", "Hallo!"),
    ("it", "Italiano", "Italian", "IT", "it", "Ciao!"),
    ("pt", "Português", "Portuguese", "BR", "br", "Olá!"),
    ("ja", "日本語", "Japanese", "JP", "jp", "こんにちは"),
    ("ko", "한국어", "Korean", "KR", "kr", "안녕하세요"),
    ("zh-CN", "简体中文", "Chinese Simplified", "CN", "cn", "你好"),
    ("zh-TW", "繁體中文", "Chinese Traditional", "TW", "tw", "你好"),
    ("bg", "Български", "Bulgarian", "BG", "bg", "Здравей!"),
    ("ca", "Català", "Catalan", "ES", "es", "Hola!"),
    ("cs", "Čeština", "Czech", "CZ", "cz", "Ahoj!"),
    ("da", "Dansk", "Danish", "DK", "dk", "Hej!"),
    ("el", "Ελληνικά", "Greek", "GR", "gr", "Γεια!"),
    ("et", "Eesti", "Estonian", "EE", "ee", "Tere!"),
    ("eu", "Euskara", "Basque", "ES", "es", "Kaixo!"),
    ("fi", "Suomi", "Finnish", "FI", "fi", "Hei!"),
    ("gl", "Galego", "Galician", "ES", "es", "Ola!"),
    ("hi", "हिन्दी", "Hindi", "IN", "in", "नमस्ते"),
    ("hr", "Hrvatski", "Croatian", "HR", "hr", "Bok!"),
    ("hu", "Magyar", "Hungarian", "HU", "hu", "Szia!"),
    ("id", "Bahasa Indonesia", "Indonesian", "ID", "us", "Halo!"),
    ("lt", "Lietuvių", "Lithuanian", "LT", "lt", "Labas!"),
    ("lv", "Latviešu", "Latvian", "LV", "lv", "Sveiki!"),
    ("nb", "Norsk bokmål", "Norwegian", "NO", "no", "Hei!"),
    ("nl", "Nederlands", "Dutch", "NL", "us", "Hallo!"),
    ("pl", "Polski", "Polish", "PL", "pl", "Cześć!"),
    ("ro", "Română", "Romanian", "RO", "ro", "Salut!"),
    ("ru", "Русский", "Russian", "RU", "ru", "Привет!"),
    ("sk", "Slovenčina", "Slovak", "SK", "sk", "Ahoj!"),
    ("sl", "Slovenščina", "Slovenian", "SI", "si", "Živjo!"),
    ("sr", "Српски", "Serbian", "RS", "rs", "Здраво!"),
    ("sv", "Svenska", "Swedish", "SE", "se", "Hej!"),
    ("th", "ไทย", "Thai", "TH", "th", "สวัสดี"),
    ("tr", "Türkçe", "Turkish", "TR", "tr", "Merhaba!"),
    ("uk", "Українська", "Ukrainian", "UA", "ua", "Привіт!"),
    ("vi", "Tiếng Việt", "Vietnamese", "VN", "us", "Xin chào!"),
];
// untranslated: to here

pub fn lang_name(id: &str) -> &str {
    LANGUAGES.iter().find(|l| l.0 == id).map_or(id, |l| l.1)
}
pub fn lang_latin(id: &str) -> &str {
    LANGUAGES.iter().find(|l| l.0 == id).map_or(id, |l| l.2)
}
pub fn lang_country(id: &str) -> &str {
    LANGUAGES.iter().find(|l| l.0 == id).map_or("US", |l| l.3) // untranslated
}
pub fn lang_keyboard(id: &str) -> &str {
    LANGUAGES.iter().find(|l| l.0 == id).map_or("us", |l| l.4) // untranslated
}
pub fn lang_hello(id: &str) -> &str {
    LANGUAGES.iter().find(|l| l.0 == id).map_or("Hello!", |l| l.5) // untranslated
}

pub fn own_tongue(system: &str) -> String {
    let clean = system.split(['.', '@']).next().unwrap_or(system);
    let mut parts = clean.split(['_', '-']);
    let l = parts.next().unwrap_or("en"); // untranslated
    if let Some(r) = parts.next() {
        let joined = format!("{l}-{r}");
        if LANGUAGES.iter().any(|x| x.0 == joined) {
            return joined;
        }
    }
    if LANGUAGES.iter().any(|x| x.0 == l) {
        l.to_string()
    } else {
        "en".into() // untranslated
    }
}

#[derive(Debug, Clone)]
pub struct OfferedLang {
    pub id: String,
    pub full: bool,
}

pub fn offered_languages(spoken: &[String], formats: &[String]) -> Vec<OfferedLang> {
    let mut out: Vec<OfferedLang> = LANGUAGES
        .iter()
        .filter(|l| spoken.iter().any(|s| s == l.0))
        .map(|l| OfferedLang { id: l.0.into(), full: true })
        .collect();
    let mut rest: Vec<OfferedLang> = LANGUAGES
        .iter()
        .filter(|l| {
            !out.iter().any(|o| o.id == l.0)
                && formats.iter().any(|f| {
                    if l.0.contains('-') {
                        f == &l.0.replace('-', "_")
                    } else {
                        f.starts_with(&format!("{}_", l.0))
                    }
                })
        })
        .map(|l| OfferedLang { id: l.0.into(), full: false })
        .collect();
    rest.sort_by(|a, b| lang_latin(&a.id).cmp(lang_latin(&b.id)));
    out.extend(rest);
    if out.is_empty() {
        out.push(OfferedLang { id: "en".into(), full: true }); // untranslated
    }
    out
}

pub fn pick_locale(tongue: &str, country: &str, formats: &[String]) -> String {
    let csv = formats.join(",");
    blood::installer_locale_pick(tongue, country, lang_country(tongue), &csv)
}

// ── Timezone IDs matching `apps/installer/map/world.png` (`Zones.js`) ───────
// untranslated: from here, IANA timezone IDs
pub const ZONES: &[&str] = &[
    "Africa/Abidjan","Africa/Accra","Africa/Addis_Ababa","Africa/Algiers","Africa/Asmara","Africa/Bamako","Africa/Bangui","Africa/Banjul","Africa/Bissau","Africa/Blantyre","Africa/Brazzaville","Africa/Bujumbura","Africa/Cairo","Africa/Casablanca","Africa/Ceuta","Africa/Conakry","Africa/Dakar","Africa/Dar_es_Salaam","Africa/Djibouti","Africa/Douala","Africa/El_Aaiun","Africa/Freetown","Africa/Gaborone","Africa/Harare","Africa/Johannesburg","Africa/Juba","Africa/Kampala","Africa/Khartoum","Africa/Kigali","Africa/Kinshasa","Africa/Lagos","Africa/Libreville","Africa/Lome","Africa/Luanda","Africa/Lubumbashi","Africa/Lusaka","Africa/Malabo","Africa/Maputo","Africa/Maseru","Africa/Mbabane","Africa/Mogadishu","Africa/Monrovia","Africa/Nairobi","Africa/Ndjamena","Africa/Niamey","Africa/Nouakchott","Africa/Ouagadougou","Africa/Porto-Novo","Africa/Sao_Tome","Africa/Tripoli","Africa/Tunis","Africa/Windhoek",
    "America/Adak","America/Anchorage","America/Anguilla","America/Antigua","America/Araguaina","America/Argentina/Buenos_Aires","America/Argentina/Catamarca","America/Argentina/Cordoba","America/Argentina/Jujuy","America/Argentina/La_Rioja","America/Argentina/Mendoza","America/Argentina/Rio_Gallegos","America/Argentina/Salta","America/Argentina/San_Juan","America/Argentina/San_Luis","America/Argentina/Tucuman","America/Argentina/Ushuaia","America/Aruba","America/Asuncion","America/Atikokan","America/Bahia","America/Bahia_Banderas","America/Barbados","America/Belem","America/Belize","America/Blanc-Sablon","America/Boa_Vista","America/Bogota","America/Boise","America/Cambridge_Bay","America/Campo_Grande","America/Cancun","America/Caracas","America/Cayenne","America/Cayman","America/Chicago","America/Chihuahua","America/Ciudad_Juarez","America/Costa_Rica","America/Coyhaique","America/Creston","America/Cuiaba","America/Curacao","America/Danmarkshavn","America/Dawson","America/Dawson_Creek","America/Denver","America/Detroit","America/Dominica","America/Edmonton","America/Eirunepe","America/El_Salvador","America/Fort_Nelson","America/Fortaleza","America/Glace_Bay","America/Goose_Bay","America/Grand_Turk","America/Grenada","America/Guadeloupe","America/Guatemala","America/Guayaquil","America/Guyana","America/Halifax","America/Havana","America/Hermosillo","America/Indiana/Indianapolis","America/Indiana/Knox","America/Indiana/Marengo","America/Indiana/Petersburg","America/Indiana/Tell_City","America/Indiana/Vevay","America/Indiana/Vincennes","America/Indiana/Winamac","America/Inuvik","America/Iqaluit","America/Jamaica","America/Juneau","America/Kentucky/Louisville","America/Kentucky/Monticello","America/Kralendijk","America/La_Paz","America/Lima","America/Los_Angeles","America/Lower_Princes","America/Maceio","America/Managua","America/Manaus","America/Marigot","America/Martinique","America/Matamoros","America/Mazatlan","America/Menominee","America/Merida","America/Metlakatla","America/Mexico_City","America/Miquelon","America/Moncton","America/Monterrey","America/Montevideo","America/Montserrat","America/Nassau","America/New_York","America/Nome","America/Noronha","America/North_Dakota/Beulah","America/North_Dakota/Center","America/North_Dakota/New_Salem","America/Nuuk","America/Ojinaga","America/Panama","America/Paramaribo","America/Phoenix","America/Port-au-Prince","America/Port_of_Spain","America/Porto_Velho","America/Puerto_Rico","America/Punta_Arenas","America/Rankin_Inlet","America/Recife","America/Regina","America/Resolute","America/Rio_Branco","America/Santarem","America/Santiago","America/Santo_Domingo","America/Sao_Paulo","America/Scoresbysund","America/Sitka","America/St_Barthelemy","America/St_Johns","America/St_Kitts","America/St_Lucia","America/St_Thomas","America/St_Vincent","America/Swift_Current","America/Tegucigalpa","America/Thule","America/Tijuana","America/Toronto","America/Tortola","America/Vancouver","America/Whitehorse","America/Winnipeg","America/Yakutat",
    "Antarctica/Casey","Antarctica/Davis","Antarctica/DumontDUrville","Antarctica/Macquarie","Antarctica/Mawson","Antarctica/McMurdo","Antarctica/Palmer","Antarctica/Rothera","Antarctica/Syowa","Antarctica/Troll","Antarctica/Vostok","Arctic/Longyearbyen",
    "Asia/Aden","Asia/Almaty","Asia/Amman","Asia/Anadyr","Asia/Aqtau","Asia/Aqtobe","Asia/Ashgabat","Asia/Atyrau","Asia/Baghdad","Asia/Bahrain","Asia/Baku","Asia/Bangkok","Asia/Barnaul","Asia/Beirut","Asia/Bishkek","Asia/Brunei","Asia/Chita","Asia/Colombo","Asia/Damascus","Asia/Dhaka","Asia/Dili","Asia/Dubai","Asia/Dushanbe","Asia/Famagusta","Asia/Gaza","Asia/Hebron","Asia/Ho_Chi_Minh","Asia/Hong_Kong","Asia/Hovd","Asia/Irkutsk","Asia/Jakarta","Asia/Jayapura","Asia/Jerusalem","Asia/Kabul","Asia/Kamchatka","Asia/Karachi","Asia/Kathmandu","Asia/Khandyga","Asia/Kolkata","Asia/Krasnoyarsk","Asia/Kuala_Lumpur","Asia/Kuching","Asia/Kuwait","Asia/Macau","Asia/Magadan","Asia/Makassar","Asia/Manila","Asia/Muscat","Asia/Nicosia","Asia/Novokuznetsk","Asia/Novosibirsk","Asia/Omsk","Asia/Oral","Asia/Phnom_Penh","Asia/Pontianak","Asia/Pyongyang","Asia/Qatar","Asia/Qostanay","Asia/Qyzylorda","Asia/Riyadh","Asia/Sakhalin","Asia/Samarkand","Asia/Seoul","Asia/Shanghai","Asia/Singapore","Asia/Srednekolymsk","Asia/Taipei","Asia/Tashkent","Asia/Tbilisi","Asia/Tehran","Asia/Thimphu","Asia/Tokyo","Asia/Tomsk","Asia/Ulaanbaatar","Asia/Urumqi","Asia/Ust-Nera","Asia/Vientiane","Asia/Vladivostok","Asia/Yakutsk","Asia/Yangon","Asia/Yekaterinburg","Asia/Yerevan",
    "Atlantic/Azores","Atlantic/Bermuda","Atlantic/Canary","Atlantic/Cape_Verde","Atlantic/Faroe","Atlantic/Madeira","Atlantic/Reykjavik","Atlantic/South_Georgia","Atlantic/St_Helena","Atlantic/Stanley",
    "Australia/Adelaide","Australia/Brisbane","Australia/Broken_Hill","Australia/Darwin","Australia/Eucla","Australia/Hobart","Australia/Lindeman","Australia/Lord_Howe","Australia/Melbourne","Australia/Perth","Australia/Sydney",
    "Europe/Amsterdam","Europe/Andorra","Europe/Astrakhan","Europe/Athens","Europe/Belgrade","Europe/Berlin","Europe/Bratislava","Europe/Brussels","Europe/Bucharest","Europe/Budapest","Europe/Busingen","Europe/Chisinau","Europe/Copenhagen","Europe/Dublin","Europe/Gibraltar","Europe/Guernsey","Europe/Helsinki","Europe/Isle_of_Man","Europe/Istanbul","Europe/Jersey","Europe/Kaliningrad","Europe/Kirov","Europe/Kyiv","Europe/Lisbon","Europe/Ljubljana","Europe/London","Europe/Luxembourg","Europe/Madrid","Europe/Malta","Europe/Mariehamn","Europe/Minsk","Europe/Monaco","Europe/Moscow","Europe/Oslo","Europe/Paris","Europe/Podgorica","Europe/Prague","Europe/Riga","Europe/Rome","Europe/Samara","Europe/San_Marino","Europe/Sarajevo","Europe/Saratov","Europe/Simferopol","Europe/Skopje","Europe/Sofia","Europe/Stockholm","Europe/Tallinn","Europe/Tirane","Europe/Ulyanovsk","Europe/Vaduz","Europe/Vatican","Europe/Vienna","Europe/Vilnius","Europe/Volgograd","Europe/Warsaw","Europe/Zagreb","Europe/Zurich",
    "Indian/Antananarivo","Indian/Chagos","Indian/Christmas","Indian/Cocos","Indian/Comoro","Indian/Kerguelen","Indian/Mahe","Indian/Maldives","Indian/Mauritius","Indian/Mayotte","Indian/Reunion",
    "Pacific/Apia","Pacific/Auckland","Pacific/Bougainville","Pacific/Chatham","Pacific/Chuuk","Pacific/Easter","Pacific/Efate","Pacific/Fakaofo","Pacific/Fiji","Pacific/Funafuti","Pacific/Galapagos","Pacific/Gambier","Pacific/Guadalcanal","Pacific/Guam","Pacific/Honolulu","Pacific/Kanton","Pacific/Kiritimati","Pacific/Kosrae","Pacific/Kwajalein","Pacific/Majuro","Pacific/Marquesas","Pacific/Midway","Pacific/Nauru","Pacific/Niue","Pacific/Norfolk","Pacific/Noumea","Pacific/Pago_Pago","Pacific/Palau","Pacific/Pitcairn","Pacific/Pohnpei","Pacific/Port_Moresby","Pacific/Rarotonga","Pacific/Saipan","Pacific/Tahiti","Pacific/Tarawa","Pacific/Tongatapu","Pacific/Wake","Pacific/Wallis",
];
// untranslated: to here

pub fn zone_number(zone: &str) -> f32 {
    ZONES.iter().position(|&z| z == zone).map_or(0.0, |i| (i + 1) as f32)
}

// ── Programs offered (`Shop.js`) ────────────────────────────────────────────
pub struct ShopItem {
    pub id: &'static str, // empty = already included (Firefox)
    pub name: &'static str,
    pub icon: &'static str,
    pub rgb: [u8; 3],
    pub what: &'static str,
    pub mb: u32,
}

impl ShopItem {
    pub fn color(&self) -> Color {
        Color::srgb_u8(self.rgb[0], self.rgb[1], self.rgb[2])
    }
}

pub struct ShopKind {
    pub id: &'static str,
    pub icon: &'static str,
    pub list: &'static [ShopItem],
}

// untranslated: from here, program names and internal keys
pub const SHOP_KINDS: &[ShopKind] = &[
    ShopKind {
        id: "internet",
        icon: "globe",
        list: &[
            ShopItem { id: "", name: "Firefox", icon: "globe", rgb: [0xFF, 0xB1, 0x99], what: "browser", mb: 0 },
            ShopItem { id: "com.google.Chrome", name: "Chrome", icon: "globe", rgb: [0xA9, 0xD2, 0xFF], what: "google", mb: 120 },
            ShopItem { id: "com.brave.Browser", name: "Brave", icon: "globe", rgb: [0xFF, 0xC7, 0x9A], what: "noads", mb: 237 },
        ],
    },
    ShopKind {
        id: "office",
        icon: "sheet",
        list: &[
            ShopItem { id: "org.libreoffice.LibreOffice", name: "LibreOffice", icon: "sheet", rgb: [0x8F, 0xD6, 0xA6], what: "office", mb: 335 },
            ShopItem { id: "org.mozilla.thunderbird", name: "Thunderbird", icon: "note", rgb: [0x8F, 0xC3, 0xF2], what: "mail", mb: 135 },
            ShopItem { id: "org.onlyoffice.desktopeditors", name: "ONLYOFFICE", icon: "docs", rgb: [0xFF, 0xB9, 0xA0], what: "likeoffice", mb: 439 },
            ShopItem { id: "md.obsidian.Obsidian", name: "Obsidian", icon: "book", rgb: [0xC5, 0xB3, 0xFF], what: "notes", mb: 238 },
        ],
    },
    ShopKind {
        id: "talk",
        icon: "people",
        list: &[
            ShopItem { id: "com.rtosta.zapzap", name: "WhatsApp", icon: "phone", rgb: [0x97, 0xE6, 0xB4], what: "zapzap", mb: 146 },
            ShopItem { id: "org.telegram.desktop", name: "Telegram", icon: "people", rgb: [0x9A, 0xD4, 0xF5], what: "messages", mb: 128 },
            ShopItem { id: "com.discordapp.Discord", name: "Discord", icon: "headset", rgb: [0xB7, 0xB0, 0xFF], what: "voice", mb: 253 },
            ShopItem { id: "us.zoom.Zoom", name: "Zoom", icon: "camera", rgb: [0x9D, 0xB8, 0xFF], what: "meetings", mb: 220 },
            ShopItem { id: "org.signal.Signal", name: "Signal", icon: "lock", rgb: [0xA9, 0xC4, 0xFF], what: "private", mb: 158 },
        ],
    },
    ShopKind {
        id: "media",
        icon: "music",
        list: &[
            ShopItem { id: "org.videolan.VLC", name: "VLC", icon: "play", rgb: [0xFF, 0xBD, 0x80], what: "video", mb: 58 },
            ShopItem { id: "com.spotify.Client", name: "Spotify", icon: "music", rgb: [0x93, 0xE2, 0xA0], what: "music", mb: 150 },
            ShopItem { id: "org.audacityteam.Audacity", name: "Audacity", icon: "mic", rgb: [0xFF, 0xD9, 0x8A], what: "sound", mb: 50 },
        ],
    },
    ShopKind {
        id: "games",
        icon: "gamepad",
        list: &[
            ShopItem { id: "com.valvesoftware.Steam", name: "Steam", icon: "gamepad", rgb: [0xA9, 0xB6, 0xD9], what: "steam", mb: 36 },
            ShopItem { id: "com.heroicgameslauncher.hgl", name: "Heroic", icon: "play", rgb: [0xE7, 0xB7, 0xF0], what: "heroic", mb: 324 },
            ShopItem { id: "org.prismlauncher.PrismLauncher", name: "Prism Launcher", icon: "folder", rgb: [0xA8, 0xE0, 0xB0], what: "minecraft", mb: 42 },
            ShopItem { id: "com.usebottles.bottles", name: "Bottles", icon: "store", rgb: [0xA8, 0xD8, 0xF5], what: "windows", mb: 195 },
        ],
    },
    ShopKind {
        id: "create",
        icon: "brush",
        list: &[
            ShopItem { id: "org.gimp.GIMP", name: "GIMP", icon: "wand", rgb: [0xE3, 0xC7, 0x9A], what: "photos", mb: 103 },
            ShopItem { id: "org.kde.krita", name: "Krita", icon: "brush", rgb: [0xF7, 0xA9, 0xD0], what: "paint", mb: 269 },
            ShopItem { id: "org.inkscape.Inkscape", name: "Inkscape", icon: "image", rgb: [0xC4, 0xCC, 0xD4], what: "logos", mb: 99 },
            ShopItem { id: "org.blender.Blender", name: "Blender", icon: "globe", rgb: [0xFF, 0xC7, 0x9A], what: "three", mb: 509 },
            ShopItem { id: "org.kde.kdenlive", name: "Kdenlive", icon: "video", rgb: [0x9F, 0xDC, 0xF0], what: "cut", mb: 110 },
            ShopItem { id: "com.obsproject.Studio", name: "OBS Studio", icon: "camera", rgb: [0xC4, 0xCC, 0xD4], what: "record", mb: 225 },
        ],
    },
    ShopKind {
        id: "code",
        icon: "code",
        list: &[
            ShopItem { id: "com.visualstudio.code", name: "VS Code", icon: "code", rgb: [0x86, 0xC8, 0xFF], what: "vscode", mb: 130 },
            ShopItem { id: "dev.zed.Zed", name: "Zed", icon: "code", rgb: [0xC4, 0xCC, 0xD4], what: "zed", mb: 106 },
            ShopItem { id: "io.podman_desktop.PodmanDesktop", name: "Podman Desktop", icon: "drive", rgb: [0xC5, 0xB3, 0xFF], what: "containers", mb: 177 },
        ],
    },
];
// untranslated: to here

pub fn shop_kind_name(id: &str) -> String {
    match id {
        "internet" => say("Internet"),
        "office" => say("Office"),
        "talk" => say("Talking"),
        "media" => say("Music and video"),
        "games" => say("Games"),
        "create" => say("Creating"),
        "code" => say("Coding"),
        _ => id.into(),
    }
}

pub fn shop_what(key: &str) -> String {
    match key {
        "browser" => say("Browser"),
        "google" => say("Google's browser"),
        "noads" => say("A browser without ads"),
        "office" => say("Documents, sheets, and slides"),
        "mail" => say("Mail and calendar"),
        "likeoffice" => say("The closest one to Office"),
        "notes" => say("Linked notes"),
        "zapzap" => say("With ZapZap"),
        "messages" => say("Messages"),
        "voice" => say("Voice and communities"),
        "meetings" => say("Meetings"),
        "private" => say("Private messages"),
        "video" => say("Opens any video"),
        "music" => say("Music online"),
        "sound" => say("Record and edit sound"),
        "steam" => say("Your games"),
        "heroic" => say("Games from Epic and GOG"),
        "minecraft" => "Minecraft".into(), // untranslated
        "windows" => say("Windows programs"),
        "photos" => say("Edit photos"),
        "paint" => say("Draw and paint"),
        "logos" => say("Logos and illustration"),
        "three" => say("3D animation"),
        "cut" => say("Edit videos"),
        "record" => say("Record and stream"),
        "vscode" => say("Microsoft's editor"),
        "zed" => say("A very fast editor"),
        "containers" => say("Containers"),
        _ => String::new(),
    }
}

pub fn shop_total_mb(ids: &[String]) -> u32 {
    ids.iter()
        .map(|id| {
            SHOP_KINDS
                .iter()
                .flat_map(|k| k.list.iter())
                .find(|a| a.id == id)
                .map_or(0, |a| a.mb)
        })
        .sum()
}

pub fn shop_app_name(id: &str) -> String {
    SHOP_KINDS
        .iter()
        .flat_map(|k| k.list.iter())
        .find(|a| a.id == id)
        .map_or_else(|| id.to_string(), |a| a.name.to_string())
}

pub fn weight_label(mb: u32) -> String {
    if mb >= 950 {
        let gb = format!("{:.1}", mb as f64 / 1000.0);
        fill("%1 GB", &[&gb])
    } else {
        fill("%1 MB", &[&mb.to_string()])
    }
}

pub fn gb_round(bytes: u64) -> u64 {
    ((bytes as f64) / (GIB as f64)).round() as u64
}

// ── Places, Keyboards, Hardware, Disks, Wi-Fi ───────────────────────────────
#[derive(Debug, Clone)]
pub struct City {
    pub zone: String,
    pub city: String,
    pub country: String,
    pub code: String,
    pub lat: f64,
    pub lon: f64,
    pub layout: String,
}

#[derive(Debug, Clone)]
pub struct VariantInfo {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct LayoutInfo {
    pub id: String,
    pub name: String,
    pub variants: Vec<VariantInfo>,
}

#[derive(Debug, Clone, Default)]
pub struct PlacesData {
    pub cities: Vec<City>,
    pub formats: Vec<String>,
    pub layouts: Vec<LayoutInfo>,
    pub spoken: Vec<String>,
    pub countries: std::collections::HashMap<String, std::collections::HashMap<String, String>>,
    pub keyboards: std::collections::HashMap<String, std::collections::HashMap<String, String>>,
}

impl PlacesData {
    pub fn from_json(v: &Value) -> Self {
        let cities = v
            .get("cities")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|c| {
                        Some(City {
                            zone: c.get("zone")?.as_str()?.into(),
                            city: c.get("city")?.as_str()?.into(),
                            country: c.get("country").and_then(Value::as_str).unwrap_or("").into(),
                            code: c.get("code").and_then(Value::as_str).unwrap_or("").into(),
                            lat: c.get("lat").and_then(Value::as_f64).unwrap_or(0.0),
                            lon: c.get("lon").and_then(Value::as_f64).unwrap_or(0.0),
                            layout: c.get("layout").and_then(Value::as_str).unwrap_or("us").into(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let formats = v
            .get("formats")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(ToString::to_string).collect())
            .unwrap_or_default();
        let spoken = v
            .get("spoken")
            .and_then(Value::as_array)
            .map(|a| a.iter().filter_map(Value::as_str).map(ToString::to_string).collect())
            .unwrap_or_else(|| vec!["en".into()]); // untranslated
        let layouts = v
            .get("layouts")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|l| {
                        let id = l.get("id")?.as_str()?.to_string();
                        let name = l.get("name").and_then(Value::as_str).unwrap_or(&id).to_string();
                        let variants = l
                            .get("variants")
                            .and_then(Value::as_array)
                            .map(|va| {
                                va.iter()
                                    .filter_map(|vv| {
                                        Some(VariantInfo {
                                            id: vv.get("id")?.as_str()?.into(),
                                            name: vv.get("name").and_then(Value::as_str).unwrap_or("").into(),
                                        })
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        Some(LayoutInfo { id, name, variants })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let parse_map = |field: &str| {
            let mut out = std::collections::HashMap::new();
            if let Some(obj) = v.get(field).and_then(Value::as_object) {
                for (lang, sub) in obj {
                    let mut inner = std::collections::HashMap::new();
                    if let Some(m) = sub.as_object() {
                        for (k, val) in m {
                            if let Some(s) = val.as_str() {
                                inner.insert(k.clone(), s.to_string());
                            }
                        }
                    }
                    out.insert(lang.clone(), inner);
                }
            }
            out
        };
        Self {
            cities,
            formats,
            layouts,
            spoken,
            countries: parse_map("countries"),
            keyboards: parse_map("keyboards"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct KeyCap {
    pub code: u32,
    pub low: String,
    pub high: String,
    pub alt: String,
}

#[derive(Debug, Clone, Default)]
pub struct KeyboardPrinted {
    pub layout: String,
    pub variant: String,
    pub rows: Vec<Vec<KeyCap>>,
}

impl KeyboardPrinted {
    pub fn from_json(v: &Value) -> Self {
        let rows = v
            .get("rows")
            .and_then(Value::as_array)
            .map(|ra| {
                ra.iter()
                    .map(|r| {
                        r.as_array()
                            .map(|ka| {
                                ka.iter()
                                    .map(|k| KeyCap {
                                        code: k.get("code").and_then(Value::as_u64).unwrap_or(0) as u32,
                                        low: k.get("low").and_then(Value::as_str).unwrap_or("").into(),
                                        high: k.get("high").and_then(Value::as_str).unwrap_or("").into(),
                                        alt: k.get("alt").and_then(Value::as_str).unwrap_or("").into(),
                                    })
                                    .collect()
                            })
                            .unwrap_or_default()
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            layout: v.get("layout").and_then(Value::as_str).unwrap_or("").into(),
            variant: v.get("variant").and_then(Value::as_str).unwrap_or("").into(),
            rows,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct CardInfo {
    pub name: String,
    pub maker: String,
    pub strong: bool,
}

#[derive(Debug, Clone, Default)]
pub struct PartHw {
    pub kind: String,
    pub ready: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ComputerInfo {
    pub name: String,
    pub processor: String,
    pub memory: u64,
    pub laptop: bool,
    pub nvidia: bool,
    pub two: bool,
    pub calm: bool,
    pub cards: Vec<CardInfo>,
    pub parts: Vec<PartHw>,
}

impl ComputerInfo {
    pub fn from_json(v: &Value) -> Self {
        let cards = v
            .get("cards")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|c| CardInfo {
                        name: c.get("name").and_then(Value::as_str).unwrap_or("").into(),
                        maker: c.get("maker").and_then(Value::as_str).unwrap_or("").into(),
                        strong: c.get("strong").and_then(Value::as_bool).unwrap_or(false),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let parts = v
            .get("parts")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|p| PartHw {
                        kind: p.get("kind").and_then(Value::as_str).unwrap_or("").into(),
                        ready: p.get("ready").and_then(Value::as_bool).unwrap_or(true),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            name: v.get("name").and_then(Value::as_str).unwrap_or("").into(),
            processor: v.get("processor").and_then(Value::as_str).unwrap_or("").into(),
            memory: v.get("memory").and_then(Value::as_u64).unwrap_or(0),
            laptop: v.get("laptop").and_then(Value::as_bool).unwrap_or(false),
            nvidia: v.get("nvidia").and_then(Value::as_bool).unwrap_or(false),
            two: v.get("two").and_then(Value::as_bool).unwrap_or(false),
            calm: v.get("calm").and_then(Value::as_bool).unwrap_or(false),
            cards,
            parts,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Partition {
    pub number: u32,
    pub path: String,
    pub kind: String, // windows | linux | efi | data | recovery | reserved | free
    pub name: String,
    pub start: u64,
    pub size: u64,
    pub used: u64,
}

#[derive(Debug, Clone, Default)]
pub struct BesideInfo {
    pub from: String,
    pub least: u64,
    pub most: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ReplaceInfo {
    pub path: String,
    pub size: u64,
    pub remove: Vec<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct DiskWays {
    pub beside: Option<BesideInfo>,
    pub replace: Vec<ReplaceInfo>,
    pub erase: bool,
    pub reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct DiskInfo {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub external: bool,
    pub table: String,
    pub seal: String,
    pub first: u64,
    pub last: u64,
    pub parts: Vec<Partition>,
    pub ways: DiskWays,
}

impl DiskInfo {
    pub fn from_json(v: &Value) -> Option<Self> {
        let path = v.get("path")?.as_str()?.to_string();
        let size = v.get("size").and_then(Value::as_u64).unwrap_or(0);
        let parts = v
            .get("parts")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|p| Partition {
                        number: p.get("number").and_then(Value::as_u64).unwrap_or(0) as u32,
                        path: p.get("path").and_then(Value::as_str).unwrap_or("").into(),
                        kind: p.get("kind").and_then(Value::as_str).unwrap_or("").into(),
                        name: p.get("name").and_then(Value::as_str).unwrap_or("").into(),
                        start: p.get("start").and_then(Value::as_u64).unwrap_or(0),
                        size: p.get("size").and_then(Value::as_u64).unwrap_or(0),
                        used: p.get("used").and_then(Value::as_u64).unwrap_or(0),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let wv = v.get("ways");
        let beside = wv
            .and_then(|w| w.get("beside"))
            .filter(|x| x.is_object())
            .map(|b| BesideInfo {
                from: b.get("from").and_then(Value::as_str).unwrap_or("").into(),
                least: b.get("least").and_then(Value::as_u64).unwrap_or(0),
                most: b.get("most").and_then(Value::as_u64).unwrap_or(0),
            });
        let replace = wv
            .and_then(|w| w.get("replace"))
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .map(|r| ReplaceInfo {
                        path: r.get("path").and_then(Value::as_str).unwrap_or("").into(),
                        size: r.get("size").and_then(Value::as_u64).unwrap_or(0),
                        remove: r
                            .get("remove")
                            .and_then(Value::as_array)
                            .map(|na| na.iter().filter_map(|x| x.as_u64().map(|u| u as u32)).collect())
                            .unwrap_or_default(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        let ways = DiskWays {
            beside,
            replace,
            erase: wv.and_then(|w| w.get("erase")).and_then(Value::as_bool).unwrap_or(false),
            reason: wv.and_then(|w| w.get("reason")).and_then(Value::as_str).unwrap_or("").into(),
        };
        Some(Self {
            path,
            name: v.get("name").and_then(Value::as_str).unwrap_or("").into(),
            size,
            external: v.get("external").and_then(Value::as_bool).unwrap_or(false),
            table: v.get("table").and_then(Value::as_str).unwrap_or("gpt").into(),
            seal: v.get("seal").and_then(Value::as_str).unwrap_or("").into(),
            first: v.get("first").and_then(Value::as_u64).unwrap_or(MIB),
            last: v.get("last").and_then(Value::as_u64).unwrap_or(size.saturating_sub(MIB)),
            parts,
            ways,
        })
    }
}

pub fn piece_name(p: &Partition) -> String {
    match p.kind.as_str() {
        "free" => say("Unused space"),
        "efi" => said("Startup", "installer"),
        "recovery" => say("Windows recovery"),
        "reserved" => say("Reserved"),
        _ => if !p.name.is_empty() { p.name.clone() } else { say("Files") },
    }
}

// ── Manual partitioning (`Share.js` + Blood) ────────────────────────────────
pub const SHARE_USES: &[&str] = &["root", "home", "efi", "boot", "swap", "data"]; // untranslated

pub fn use_kind_code(u: &str) -> i32 {
    match u {
        "root" => 0,
        "home" => 1,
        "efi" => 2,
        "boot" => 3,
        "swap" => 4,
        _ => 5,
    }
}

pub fn share_least_bytes(u: &str) -> u64 {
    (blood::installer_share_least_mib(use_kind_code(u)).max(1) as u64) * MIB
}

#[derive(Debug, Clone)]
pub struct ManualSpace {
    pub use_kind: String, // root | home | efi | boot | swap | data
    pub start: u64,
    pub size: u64,
    pub format: String,   // ext4 | btrfs | xfs
}

#[derive(Debug, Clone)]
pub enum StripKind {
    Part(Partition),
    Space(ManualSpace, usize),
    Free,
}

#[derive(Debug, Clone)]
pub struct StripPiece {
    pub start: u64,
    pub size: u64,
    pub kind: StripKind,
}

fn align_up(n: u64) -> u64 {
    n.div_ceil(MIB) * MIB
}
fn align_down(n: u64) -> u64 {
    (n / MIB) * MIB
}

pub fn staying_parts<'a>(disk: &'a DiskInfo, leave: &[String]) -> Vec<&'a Partition> {
    disk.parts.iter().filter(|p| !leave.iter().any(|l| l == &p.path)).collect()
}

pub fn share_gaps(disk: &DiskInfo, leave: &[String]) -> Vec<(u64, u64)> {
    let mut stay = staying_parts(disk, leave);
    stay.sort_by_key(|p| p.start);
    let whole = stay.is_empty();
    let mut at = if whole { MIB } else { align_up(disk.first.max(MIB)) };
    let last = if whole { align_down(disk.size).saturating_sub(MIB) } else { disk.last };
    let mut out = Vec::new();
    for p in stay {
        let stop = align_down(p.start);
        if stop > at {
            out.push((at, stop - at));
        }
        at = at.max(align_up(p.start + p.size));
    }
    let stop = align_down(last);
    if stop > at {
        out.push((at, stop - at));
    }
    out
}

pub fn share_strip(disk: &DiskInfo, leave: &[String], spaces: &[ManualSpace]) -> Vec<StripPiece> {
    let mut out: Vec<StripPiece> = staying_parts(disk, leave)
        .into_iter()
        .map(|p| StripPiece { start: p.start, size: p.size, kind: StripKind::Part(p.clone()) })
        .collect();
    for (idx, sp) in spaces.iter().enumerate() {
        out.push(StripPiece { start: sp.start, size: sp.size, kind: StripKind::Space(sp.clone(), idx) });
    }
    for (gs, glen) in share_gaps(disk, leave) {
        let gend = gs + glen;
        let mut inside: Vec<&ManualSpace> = spaces.iter().filter(|s| s.start >= gs && s.start < gend).collect();
        inside.sort_by_key(|s| s.start);
        let mut at = gs;
        for s in inside {
            if s.start >= at + GIB / 4 {
                out.push(StripPiece { start: at, size: s.start - at, kind: StripKind::Free });
            }
            at = s.start + s.size;
        }
        if gend >= at + GIB / 4 {
            out.push(StripPiece { start: at, size: gend - at, kind: StripKind::Free });
        }
    }
    out.sort_by_key(|p| p.start);
    out
}

pub fn share_has_efi(disks: &[DiskInfo], disk: &DiskInfo, leave: &[String], spaces: &[ManualSpace]) -> bool {
    spaces.iter().any(|s| s.use_kind == "efi")
        || staying_parts(disk, leave).iter().any(|p| p.kind == "efi")
        || disks.iter().any(|d| d.path != disk.path && !d.external && d.parts.iter().any(|p| p.kind == "efi"))
}

pub fn share_next(disks: &[DiskInfo], disk: &DiskInfo, leave: &[String], spaces: &[ManualSpace], start: u64) -> Option<ManualSpace> {
    let free = share_strip(disk, leave, spaces)
        .into_iter()
        .find(|p| matches!(p.kind, StripKind::Free) && p.start == start)?;
    let has = |u: &str| spaces.iter().any(|s| s.use_kind == u);
    let use_kind = if !share_has_efi(disks, disk, leave, spaces) {
        "efi" // untranslated
    } else if !has("root") {
        "root" // untranslated
    } else {
        *SHARE_USES.iter().find(|&&u| u != "efi" && u != "boot" && !has(u))?
    };
    let free_mib = (free.size / MIB) as i64;
    let want_mib = blood::installer_share_want_mib(use_kind_code(use_kind), free_mib, has("home"));
    if want_mib <= 0 {
        return None;
    }
    let want_bytes = ((want_mib as u64) * MIB).min(free.size);
    Some(ManualSpace {
        use_kind: use_kind.into(),
        start: free.start,
        size: want_bytes,
        format: "ext4".into(), // untranslated
    })
}

pub fn share_apart(disks: &[DiskInfo], disk: &DiskInfo, leave: &[String]) -> Vec<ManualSpace> {
    let mut gs = share_gaps(disk, leave);
    gs.sort_by(|a, b| b.1.cmp(&a.1));
    let Some((gs_start, _)) = gs.first().copied() else { return Vec::new() };
    let mut out: Vec<ManualSpace> = Vec::new();
    for _ in 0..3 {
        let at = out.last().map_or(gs_start, |s| s.start + s.size);
        let Some(s) = share_next(disks, disk, leave, &out, at) else { break };
        if s.use_kind != "efi" && s.use_kind != "root" && s.use_kind != "home" {
            break;
        }
        out.push(s);
    }
    out
}

pub fn share_limit(disk: &DiskInfo, leave: &[String], spaces: &[ManualSpace], i: usize) -> u64 {
    let Some(s) = spaces.get(i) else { return 0 };
    let gap_end = share_gaps(disk, leave)
        .into_iter()
        .find(|&(gs, gl)| s.start >= gs && s.start < gs + gl)
        .map_or(s.start + s.size, |(gs, gl)| gs + gl);
    let next_start = spaces.iter().filter(|o| o.start > s.start).map(|o| o.start).min();
    next_start.map_or(gap_end, |ns| gap_end.min(ns))
}

pub fn share_resized(disk: &DiskInfo, leave: &[String], spaces: &[ManualSpace], i: usize, size_bytes: u64) -> Vec<ManualSpace> {
    let Some(s) = spaces.get(i) else { return spaces.to_vec() };
    let most = share_limit(disk, leave, spaces, i).saturating_sub(s.start);
    let least = share_least_bytes(&s.use_kind);
    let mut to = align_down(size_bytes).max(least);
    if most.saturating_sub(to) < GIB / 4 {
        to = most;
    }
    let final_sz = to.min(most);
    spaces
        .iter()
        .enumerate()
        .map(|(k, o)| if k == i { ManualSpace { size: final_sz, ..o.clone() } } else { o.clone() })
        .collect()
}

pub fn share_dragged(disk: &DiskInfo, leave: &[String], spaces: &[ManualSpace], i: usize, at_bytes: u64) -> Vec<ManualSpace> {
    let Some(s) = spaces.get(i) else { return spaces.to_vec() };
    let end = s.start + s.size;
    let Some(k) = spaces.iter().position(|o| o.start == end) else {
        return share_resized(disk, leave, spaces, i, at_bytes.saturating_sub(s.start));
    };
    let n = &spaces[k];
    let stop = n.start + n.size;
    let min_to = s.start + share_least_bytes(&s.use_kind);
    let max_to = stop.saturating_sub(share_least_bytes(&n.use_kind));
    let to = align_down(at_bytes).clamp(min_to, max_to.max(min_to));
    spaces
        .iter()
        .enumerate()
        .map(|(j, o)| {
            if j == i {
                ManualSpace { size: to.saturating_sub(s.start), ..o.clone() }
            } else if j == k {
                ManualSpace { start: to, size: stop.saturating_sub(to), ..o.clone() }
            } else {
                o.clone()
            }
        })
        .collect()
}

pub fn share_wrong(disks: &[DiskInfo], disk: &DiskInfo, leave: &[String], spaces: &[ManualSpace]) -> &'static str {
    if disk.table != "gpt" && !staying_parts(disk, leave).is_empty() {
        return "old"; // untranslated
    }
    if !spaces.iter().any(|s| s.use_kind == "root") {
        return "root"; // untranslated
    }
    if spaces.iter().any(|s| s.size < share_least_bytes(&s.use_kind)) {
        return "tight"; // untranslated
    }
    if !share_has_efi(disks, disk, leave, spaces) {
        return "start"; // untranslated
    }
    ""
}

// ── Wi-Fi & Install state ───────────────────────────────────────────────────
#[derive(Debug, Clone, Default)]
pub struct WifiNet {
    pub name: String,
    pub strength: f32, // 0..1
    pub secure: bool,
    pub known: bool,
    pub connected: bool,
}

#[derive(Debug, Clone, Default)]
pub struct AirState {
    pub wired: bool,
    pub has_wifi: bool,
    pub wifi_on: bool,
    pub list: Vec<WifiNet>,
    pub busy: String,
    pub wrong: String,
}

impl AirState {
    pub fn connected(&self) -> bool {
        self.wired || self.list.iter().any(|n| n.connected)
    }
    pub fn connected_name(&self) -> &str {
        self.list.iter().find(|n| n.connected).map_or("", |n| n.name.as_str())
    }
}

#[derive(Debug, Clone, Default)]
pub struct FailureInfo {
    pub error: String,
    pub detail: String,
}

/// Password strength in [0.0, 1.0] — kept strictly in Rust (never Blood).
pub fn password_strength(p: &str) -> f32 {
    if p.is_empty() {
        return 0.0;
    }
    let has_low = p.chars().any(|c| c.is_ascii_lowercase());
    let has_up = p.chars().any(|c| c.is_ascii_uppercase());
    let has_dig = p.chars().any(|c| c.is_ascii_digit());
    let has_sym = p.chars().any(|c| !c.is_alphanumeric() && c != '_');
    let kinds = usize::from(has_low) + usize::from(has_up) + usize::from(has_dig) + usize::from(has_sym);
    ((p.chars().count() as f32 / 12.0) * 0.7 + (kinds as f32 - 1.0) * 0.15).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_disk_and_checks_password_strength() {
        let d = DiskInfo {
            path: "/dev/nvme0n1".into(),
            name: "NVMe".into(),
            size: 256 * GIB,
            table: "gpt".into(),
            first: MIB,
            last: 256 * GIB - MIB,
            ..DiskInfo::default()
        };
        let spaces = share_apart(&[d.clone()], &d, &[]);
        assert_eq!(spaces.len(), 3);
        assert_eq!(spaces[0].use_kind, "efi");
        assert_eq!(spaces[1].use_kind, "root");
        assert_eq!(spaces[2].use_kind, "home");
        assert_eq!(share_wrong(&[d.clone()], &d, &[], &spaces), "");
        assert!(password_strength("") == 0.0);
        assert!(password_strength("abc") < 0.4);
        assert!(password_strength("Nakar!2026Strong") >= 0.75);
    }
}
