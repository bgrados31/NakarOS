//! Windows/macOS equivalents, typo correction, and search engine (< 30 ms).
use crate::model::{AppCard, AppIndex, fold};
use nakar_language::t;
use serde::Serialize;
use std::{collections::HashSet, time::Instant};

pub struct Equivalence {
    pub keys: &'static [&'static str],
    pub title_windows: &'static str,
    pub explanation: &'static str,
    pub apps: &'static [&'static str],
    pub included: Option<(&'static str, &'static str)>, // (nakar app, display name)
}

/// Well-known Windows and macOS apps with their real NakarOS/Flathub alternative and a 1-sentence explanation.
pub fn equivalences() -> Vec<Equivalence> {
    vec![
        Equivalence {
            keys: &["photoshop", "adobe photoshop", "ps", "fotoshop"], // untranslated
            title_windows: "Photoshop",
            explanation: t(
                "On NakarOS you can use GIMP for professional photo editing or Krita for drawing and illustration, both free.",
            ),
            apps: &[
                "org.gimp.GIMP",
                "org.kde.krita",
                "com.github.PintaProject.Pinta",
            ],
            included: None,
        },
        Equivalence {
            keys: &[
                "illustrator",
                "adobe illustrator", // untranslated
                "coreldraw",
                "corel draw", // untranslated
            ],
            title_windows: "Illustrator",
            explanation: t(
                "Inkscape creates logos, posters, and vector graphics with Illustrator-grade precision and saves to SVG and PDF.",
            ),
            apps: &["org.inkscape.Inkscape", "org.kde.krita"],
            included: None,
        },
        Equivalence {
            keys: &["lightroom", "adobe lightroom"], // untranslated
            title_windows: "Lightroom",
            explanation: t(
                "Darktable and RawTherapee develop RAW photos and organize your photo library without subscriptions.",
            ),
            apps: &["org.darktable.Darktable", "com.rawtherapee.RawTherapee"],
            included: None,
        },
        Equivalence {
            keys: &["indesign", "adobe indesign", "publisher"], // untranslated
            title_windows: "InDesign",
            explanation: t("Scribus lays out magazines, brochures, and print-ready PDF books."),
            apps: &["net.scribus.Scribus", "org.libreoffice.LibreOffice"],
            included: None,
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "word",
                "microsoft word",
                "ms word",
                "office",
                "microsoft office",
                "excel",
                "microsoft excel",
                "powerpoint",
                "microsoft powerpoint",
                // untranslated: to here
            ],
            title_windows: "Microsoft Office", // untranslated
            explanation: t(
                "LibreOffice and OnlyOffice open and save Word, Excel, and PowerPoint files (.docx, .xlsx, .pptx) for free.",
            ),
            apps: &[
                "org.libreoffice.LibreOffice",
                "org.onlyoffice.desktopeditors",
            ],
            included: None,
        },
        Equivalence {
            keys: &["winrar", "winzip", "7zip", "7-zip", "peazip"],
            title_windows: "WinRAR",
            explanation: t(
                "NakarOS already includes Archives to open, extract, and create ZIP, 7Z, TAR, and read RAR without installing anything.",
            ),
            apps: &["io.github.peazip.PeaZip"],
            included: Some(("packages", t("NakarOS Archives"))),
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "acrobat",
                "adobe reader",
                "adobe acrobat",
                "foxit",
                "sumatra",
                "lector pdf",
                // untranslated: to here
            ],
            title_windows: "Adobe Acrobat", // untranslated
            explanation: t(
                "NakarOS already includes Documents to read, annotate, sign, and organize PDFs; for more tools, Okular or PDF Arranger are great.",
            ),
            apps: &["org.kde.okular", "com.github.jeromerobert.pdfarranger"],
            included: Some(("documents", t("NakarOS Documents"))),
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "premiere",
                "adobe premiere",
                "premiere pro",
                "sony vegas",
                "vegas pro",
                "capcut",
                "filmora",
                "movie maker",
                "camtasia",
                // untranslated: to here
            ],
            title_windows: t("Premiere / video editor"),
            explanation: t(
                "Kdenlive and Shotcut edit multitrack video with effects, titles, and fast HD export.",
            ),
            apps: &[
                "org.kde.kdenlive",
                "org.shotcut.Shotcut",
                "org.openshot.OpenShot",
                "fr.handbrake.ghb",
            ],
            included: None,
        },
        Equivalence {
            keys: &["after effects", "adobe after effects"], // untranslated
            title_windows: "After Effects",                  // untranslated
            explanation: t(
                "Blender and Natron let you create animations, video compositing, and advanced visual effects for free.",
            ),
            apps: &[
                "org.blender.Blender",
                "fr.natron.Natron",
                "org.kde.kdenlive",
            ],
            included: None,
        },
        Equivalence {
            keys: &["paint", "mspaint", "paint.net", "paintnet"],
            title_windows: "Paint",
            explanation: t(
                "Pinta is light and simple for quick crops and edits like Paint.NET; Krita offers pro brushes.",
            ),
            apps: &[
                "com.github.PintaProject.Pinta",
                "org.kde.krita",
                "org.gimp.GIMP",
            ],
            included: None,
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "clip studio",
                "procreate",
                "paint tool sai",
                "sai",
                "medibang",
                "firealpaca",
                // untranslated: to here
            ],
            title_windows: "Clip Studio / Procreate", // untranslated
            explanation: t(
                "Krita is built for illustration, comics, and drawing tablets with smooth brushes and pro layers.",
            ),
            apps: &["org.kde.krita", "org.inkscape.Inkscape"],
            included: None,
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "notepad++",
                "notepad",
                "bloc de notas",
                "sublime",
                "sublime text",
                "ultraedit",
                // untranslated: to here
            ],
            title_windows: "Notepad++",
            explanation: t(
                "Kate highlights code and opens large files instantly like Notepad++, and VSCodium handles full projects.",
            ),
            apps: &[
                "org.kde.kate",
                "com.vscodium.codium",
                "org.gnome.TextEditor",
            ],
            included: None,
        },
        Equivalence {
            keys: &["vscode", "vs code", "visual studio code", "visual studio"], // untranslated
            title_windows: "Visual Studio Code",                                 // untranslated
            explanation: t(
                "VSCodium is the same open-source editor without telemetry, and Visual Studio Code is also available.",
            ),
            apps: &[
                "com.vscodium.codium",
                "com.visualstudio.code",
                "org.kde.kate",
            ],
            included: None,
        },
        Equivalence {
            keys: &["outlook", "windows mail", "apple mail"], // untranslated
            title_windows: "Outlook",
            explanation: t(
                "Thunderbird brings your email, calendar, and contacts together in one free, secure app.",
            ),
            apps: &["org.mozilla.Thunderbird", "org.gnome.Evolution"],
            included: None,
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "chrome",
                "google chrome",
                "edge",
                "microsoft edge",
                "internet explorer",
                "opera",
                "opera gx",
                // untranslated: to here
            ],
            title_windows: t("Web browser"),
            explanation: t(
                "Firefox, Brave, and Chromium offer fast browsing, extensions, and bookmark sync.",
            ),
            apps: &[
                "org.mozilla.firefox",
                "com.brave.Browser",
                "org.chromium.Chromium",
                "com.google.Chrome",
            ],
            included: None,
        },
        Equivalence {
            keys: &["discord", "teamspeak"],
            title_windows: "Discord",
            explanation: t(
                "Vesktop and Discord connect you to your servers with better Wayland and Linux audio support.",
            ),
            apps: &["dev.vencord.Vesktop", "com.discordapp.Discord"],
            included: None,
        },
        Equivalence {
            keys: &["whatsapp", "whatsapp desktop"], // untranslated
            title_windows: "WhatsApp",
            explanation: t(
                "ZapZap gives you desktop access to WhatsApp with system notifications, and Telegram or Signal are native alternatives.",
            ),
            apps: &[
                "com.rtosta.zapzap",
                "org.telegram.desktop",
                "org.signal.Signal",
            ],
            included: None,
        },
        Equivalence {
            keys: &["zoom", "teams", "microsoft teams", "skype", "meet"], // untranslated
            title_windows: t("Video calls"),
            explanation: t(
                "Zoom works directly from Flathub, and Element or Telegram make calls and meetings easy.",
            ),
            apps: &["us.zoom.Zoom", "im.riot.Riot", "org.telegram.desktop"],
            included: None,
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "epic games",
                "epic",
                "gog",
                "gog galaxy",
                "origin",
                "ea app",
                "ubisoft",
                "battle.net",
                // untranslated: to here
            ],
            title_windows: t("Windows game stores"),
            explanation: t(
                "Heroic Games Launcher and Lutris install and run your Epic, GOG, and Amazon games directly on NakarOS.",
            ),
            apps: &[
                "com.heroicgameslauncher.hgl",
                "net.lutris.Lutris",
                "com.valvesoftware.Steam",
            ],
            included: None,
        },
        Equivalence {
            keys: &["minecraft", "tlauncher", "curseforge"],
            title_windows: "Minecraft",
            explanation: t(
                "Prism Launcher manages Minecraft versions, profiles, and mods cleanly and safely.",
            ),
            apps: &["org.prismlauncher.PrismLauncher"],
            included: None,
        },
        Equivalence {
            keys: &["bandicam", "fraps", "action", "streamlabs", "shadowplay"],
            title_windows: t("Screen / game recorder"),
            explanation: t(
                "OBS Studio records gameplay and livestreams with full control over scenes, camera, and microphone.",
            ),
            apps: &["com.obsproject.Studio", "io.github.seadve.Kooha"],
            included: None,
        },
        Equivalence {
            keys: &["utorrent", "bittorrent", "ares", "emule"],
            title_windows: "uTorrent",
            explanation: t(
                "qBittorrent and Transmission download torrents fast, with no ads or bundled software.",
            ),
            apps: &[
                "org.qbittorrent.qBittorrent",
                "com.transmissionbt.Transmission",
            ],
            included: None,
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "windows media player",
                "potplayer",
                "mpc",
                "kmplayer",
                "gom player",
                "quicktime",
                // untranslated: to here
            ],
            title_windows: t("Video player"),
            explanation: t(
                "Gallery already plays your videos with subtitles; if you need discs or rare formats, VLC plays virtually anything.",
            ),
            apps: &[
                "org.videolan.VLC",
                "io.github.celluloid_player.Celluloid",
                "io.mpv.Mpv",
            ],
            included: Some(("gallery", t("NakarOS Gallery"))),
        },
        Equivalence {
            keys: &[
                "itunes",
                "winamp",
                "foobar",
                "foobar2000",
                "musicbee",
                "aimp",
            ],
            title_windows: t("Music player"),
            explanation: t(
                "NakarOS includes Music for your library, and Strawberry handles huge tagged collections.",
            ),
            apps: &[
                "org.strawberrymusicplayer.strawberry",
                "org.gnome.Rhythmbox3",
            ],
            included: Some(("music", t("NakarOS Music"))),
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "fl studio",
                "ableton",
                "cubase",
                "reaper",
                "garageband",
                "audition",
                // untranslated: to here
            ],
            title_windows: t("Music production"),
            explanation: t(
                "LMMS creates beats and melodies like FL Studio, Audacity edits audio quickly, and Ardour handles multitrack recording.",
            ),
            apps: &[
                "io.lmms.LMMS",
                "org.audacityteam.Audacity",
                "org.ardour.Ardour",
            ],
            included: None,
        },
        Equivalence {
            keys: &["autocad", "solidworks", "fusion 360", "sketchup", "revit"], // untranslated
            title_windows: "AutoCAD / CAD",                                      // untranslated
            explanation: t(
                "FreeCAD designs 3D parts and technical drawings, LibreCAD covers 2D drafting, and Blender models 3D scenes.",
            ),
            apps: &[
                "org.freecad.FreeCAD",
                "org.librecad.librecad",
                "org.blender.Blender",
            ],
            included: None,
        },
        Equivalence {
            keys: &["onenote", "notion", "evernote", "goodnotes"],
            title_windows: t("Notes & notebooks"),
            explanation: t(
                "Obsidian, Joplin, and Xournal++ organize your notes, linked knowledge, and handwritten PDF annotations.",
            ),
            apps: &[
                "md.obsidian.Obsidian",
                "net.cozic.joplin_desktop",
                "com.github.xournalpp.xournalpp",
            ],
            included: None,
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "1password",
                "lastpass",
                "dashlane",
                "keepass",
                "gestor de contrasenas",
                // untranslated: to here
            ],
            title_windows: t("Password manager"),
            explanation: t(
                "Bitwarden and KeePassXC keep all your passwords encrypted with audited security at no cost.",
            ),
            apps: &["com.bitwarden.desktop", "org.keepassxc.KeePassXC"],
            included: None,
        },
        Equivalence {
            keys: &["teamviewer", "anydesk", "parsec", "escritorio remoto"], // untranslated
            title_windows: "TeamViewer / AnyDesk",                           // untranslated
            explanation: t(
                "RustDesk and Remmina let you control another computer remotely, smoothly and securely.",
            ),
            apps: &["com.rustdesk.RustDesk", "org.remmina.Remmina"],
            included: None,
        },
        Equivalence {
            keys: &["filezilla", "winscp", "cyberduck"],
            title_windows: "FileZilla / WinSCP", // untranslated
            explanation: t(
                "FileZilla is available right here to upload and download files over FTP and SFTP.",
            ),
            apps: &["org.filezillaproject.Filezilla"],
            included: None,
        },
        Equivalence {
            keys: &["rufus", "balena etcher", "etcher", "ventoy"], // untranslated
            title_windows: t("Rufus / create USB"),
            explanation: t("Impression flashes ISO images onto USB drives safely in two clicks."),
            apps: &[
                "io.gitlab.adhami3310.Impression",
                "org.fedoraproject.MediaWriter",
            ],
            included: None,
        },
        Equivalence {
            keys: &["ccleaner", "bleachbit", "limpiador"],
            title_windows: "CCleaner",
            explanation: t(
                "NakarOS doesn't accumulate registry clutter; Flatsweep safely cleans leftover Flatpak files.",
            ),
            apps: &["io.github.giantpinkrobots.flatsweep"],
            included: None,
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "photos",
                "windows photos",
                "irfanview",
                "faststone",
                "acdsee",
                // untranslated: to here
            ],
            title_windows: t("Photo viewer"),
            explanation: t(
                "NakarOS already includes Gallery with library, memories, and editor; for advanced cataloging try digiKam.",
            ),
            apps: &["org.kde.digikam"],
            included: Some(("gallery", t("NakarOS Gallery"))),
        },
        Equivalence {
            keys: &[
                // untranslated: from here
                "explorador de archivos",
                "explorer",
                "finder",
                "total commander",
                // untranslated: to here
            ],
            title_windows: t("File Explorer"),
            explanation: t(
                "NakarOS already includes Files to organize your folders, search content, and manage USB drives.",
            ),
            apps: &[],
            included: Some(("files", t("NakarOS Files"))),
        },
        Equivalence {
            keys: &["spotify", "apple music", "deezer", "tidal"], // untranslated
            title_windows: "Spotify",
            explanation: t(
                "Spotify is available directly in the Store for your music and playlists.",
            ),
            apps: &["com.spotify.Client"],
            included: None,
        },
        Equivalence {
            keys: &["matlab", "octave", "mathematica"],
            title_windows: "MATLAB",
            explanation: t(
                "GNU Octave runs MATLAB-compatible scripts and GeoGebra helps with calculus and visual geometry.",
            ),
            apps: &["org.octave.Octave", "org.geogebra.GeoGebra"],
            included: None,
        },
        Equivalence {
            keys: &["postman", "insomnia"],
            title_windows: "Postman",
            explanation: t(
                "Bruno and Hoppscotch test REST and GraphQL APIs without requiring cloud accounts.",
            ),
            apps: &["com.usebruno.Bruno", "rest.insomnia.Insomnia"],
            included: None,
        },
        Equivalence {
            keys: &["kindle", "adobe digital editions", "epub", "ebook"], // untranslated
            title_windows: t("E-book reader"),
            explanation: t(
                "Calibre and Foliate organize and read EPUB, MOBI, and PDF books with bookmarks and dictionary.",
            ),
            apps: &[
                "com.calibre_ebook.calibre",
                "com.github.johnfactotum.Foliate",
            ],
            included: None,
        },
        Equivalence {
            keys: &["mendeley", "endnote", "referencias"],
            title_windows: "Mendeley",
            explanation: t(
                "Zotero saves research papers and PDFs and automatically generates citations.",
            ),
            apps: &["org.zotero.Zotero"],
            included: None,
        },
        Equivalence {
            keys: &["quizlet", "flashcards", "tarjetas de estudio"], // untranslated
            title_windows: t("Study flashcards"),
            explanation: t(
                "Anki uses spaced repetition to help you memorize languages, medicine, or any subject.",
            ),
            apps: &["net.ankiweb.Anki"],
            included: None,
        },
        Equivalence {
            keys: &["putty", "termius", "moba", "mobaxterm"],
            title_windows: "PuTTY",
            explanation: t(
                "On NakarOS you can connect via SSH directly from the terminal, or use Remmina to manage saved connections.",
            ),
            apps: &["org.remmina.Remmina"],
            included: None,
        },
        Equivalence {
            keys: &["virtualbox", "vmware", "maquina virtual"], // untranslated
            title_windows: "VirtualBox / VMware",               // untranslated
            explanation: t(
                "GNOME Boxes creates virtual machines in a few clicks without complex setup.",
            ),
            apps: &["org.gnome.Boxes"],
            included: None,
        },
    ]
}

/// Common typos for known names (folded form).
// untranslated: from here
pub const ERRORES_COMMON: &[(&str, &str)] = &[
    ("frefox", "firefox"),
    ("firfox", "firefox"),
    ("firefx", "firefox"),
    ("crome", "chrome"),
    ("crom", "chrome"),
    ("chorme", "chrome"),
    ("fotoshop", "photoshop"),
    ("phothoshop", "photoshop"),
    ("photshop", "photoshop"),
    ("phtoshop", "photoshop"),
    ("ilustrator", "illustrator"),
    ("ilustrador", "illustrator"),
    ("spotifi", "spotify"),
    ("spotfy", "spotify"),
    ("dicord", "discord"),
    ("discor", "discord"),
    ("discod", "discord"),
    ("liberoffice", "libreoffice"),
    ("libreofice", "libreoffice"),
    ("libroffice", "libreoffice"),
    ("blnder", "blender"),
    ("belnder", "blender"),
    ("kdenlvie", "kdenlive"),
    ("kdenilve", "kdenlive"),
    ("inkcape", "inkscape"),
    ("incscape", "inkscape"),
    ("krit", "krita"),
    ("telegra", "telegram"),
    ("telgram", "telegram"),
    ("whatsap", "whatsapp"),
    ("wasap", "whatsapp"),
    ("guasa", "whatsapp"),
    ("watsap", "whatsapp"),
    ("obstudio", "obs studio"),
    ("audaciti", "audacity"),
    ("bitwardn", "bitwarden"),
    ("keepas", "keepassxc"),
    ("qbitorent", "qbittorrent"),
    ("stean", "steam"),
    ("stema", "steam"),
    ("minecraf", "minecraft"),
    ("mincraft", "minecraft"),
    ("wrar", "winrar"),
    ("winrr", "winrar"),
    ("exel", "excel"),
    ("excell", "excel"),
    ("power point", "powerpoint"),
    ("powepoint", "powerpoint"),
    ("premierepro", "premiere"),
    ("premire", "premiere"),
    ("thundebird", "thunderbird"),
    ("tunderbird", "thunderbird"),
    ("vsc", "vscode"),
    ("obsidain", "obsidian"),
    ("zoter", "zotero"),
    ("caliber", "calibre"),
    ("handbreake", "handbrake"),
    ("freecad", "freecad"),
    ("geogebr", "geogebra"),
    ("veskto", "vesktop"),
    ("lutirs", "lutris"),
];
// untranslated: to here

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InfoEquivalence {
    pub title: String,
    pub explanation: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub included_app: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name_included: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub q: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corrected: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub equivalence: Option<InfoEquivalence>,
    pub items: Vec<AppCard>,
    pub total: usize,
    pub nix_total: usize,
    pub ms: f64,
}

/// Looks up a Windows equivalent for an already-folded query (exact or clear prefix).
pub fn search_equivalence(folded: &str) -> Option<Equivalence> {
    let q = folded.trim();
    if q.len() < 2 {
        return None;
    }
    let list = equivalences();
    // 1. Coincidencia exacta
    for eq in &list {
        if eq.keys.contains(&q) {
            return Some(Equivalence { ..*eq });
        }
    }
    // 2. Query contains a full key of >= 4 characters (e.g. "adobe photoshop cs6")
    for eq in &list {
        for &k in eq.keys {
            if k.len() >= 4
                && (q.starts_with(k)
                    || q.split_whitespace().any(|w| w == k)
                    || (q.len() >= 5 && k.starts_with(q)))
            {
                return Some(Equivalence { ..*eq });
            }
        }
    }
    // 3. Minor typo against a key of >= 5 letters
    if q.len() >= 5 && !q.contains(' ') {
        for eq in &list {
            for &k in eq.keys {
                if k.len() >= 5 && !k.contains(' ') && bounded_distance(q, k, 1).is_some() {
                    return Some(Equivalence { ..*eq });
                }
            }
        }
    }
    None
}

pub fn correct_typo(folded: &str) -> Option<&'static str> {
    let q = folded.trim();
    ERRORES_COMMON
        .iter()
        .find(|(bad, _)| *bad == q)
        .map(|(_, ok)| *ok)
}

/// Damerau-Levenshtein distance bounded by `max_d` (1 or 2). Returns None if exceeded.
/// Operates on ASCII bytes (strings are already folded to ASCII/lowercase in 99% of cases).
pub fn bounded_distance(a: &str, b: &str, max_d: usize) -> Option<usize> {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let n = ab.len();
    let m = bb.len();
    if n.abs_diff(m) > max_d {
        return None;
    }
    if n == 0 {
        return (m <= max_d).then_some(m);
    }
    if m == 0 {
        return (n <= max_d).then_some(n);
    }
    // Fast path for max_d == 1 (the vast majority of search calls)
    if max_d == 1 {
        let mut i = 0;
        let mut j = 0;
        let mut diffs = 0;
        while i < n && j < m {
            if ab[i] == bb[j] {
                i += 1;
                j += 1;
                continue;
            }
            diffs += 1;
            if diffs > 1 {
                return None;
            }
            // Transposition of two adjacent characters (e.g. "frefox" / "stema")
            if i + 1 < n && j + 1 < m && ab[i] == bb[j + 1] && ab[i + 1] == bb[j] {
                i += 2;
                j += 2;
            } else if n > m {
                i += 1;
            } else if m > n {
                j += 1;
            } else {
                i += 1;
                j += 1;
            }
        }
        if i < n || j < m {
            diffs += (n - i) + (m - j);
        }
        return (diffs <= 1).then_some(diffs);
    }

    // General case for max_d == 2 on bounded lengths (<= 48 bytes)
    if n > 48 || m > 48 {
        return None;
    }
    let mut prev2 = [0u8; 49];
    let mut prev = [0u8; 49];
    let mut curr = [0u8; 49];
    for (j, slot) in prev.iter_mut().enumerate().take(m + 1) {
        *slot = j as u8;
    }
    for i in 1..=n {
        curr[0] = i as u8;
        let mut row_min = curr[0];
        for j in 1..=m {
            let cost = u8::from(ab[i - 1] != bb[j - 1]);
            let mut v = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
            if i > 1 && j > 1 && ab[i - 1] == bb[j - 2] && ab[i - 2] == bb[j - 1] {
                v = v.min(prev2[j - 2] + 1);
            }
            curr[j] = v;
            if v < row_min {
                row_min = v;
            }
        }
        if usize::from(row_min) > max_d {
            return None;
        }
        prev2 = prev;
        prev = curr;
    }
    let d = usize::from(prev[m]);
    (d <= max_d).then_some(d)
}

fn es_sep(b: u8) -> bool {
    !b.is_ascii_alphanumeric()
}

fn score_field(text: &str, tok: &str) -> i32 {
    if text.is_empty() || tok.is_empty() {
        return 0;
    }
    if text == tok {
        return 260;
    }
    if let Some(pos) = text.find(tok) {
        let b = text.as_bytes();
        let end = pos + tok.len();
        let ini_ok = pos == 0 || es_sep(b[pos - 1]);
        let end_ok = end == b.len() || es_sep(b[end]);
        return if pos == 0 && end_ok {
            210
        } else if pos == 0 {
            175
        } else if ini_ok && end_ok {
            135
        } else if ini_ok {
            95
        } else {
            45
        };
    }
    // Per-word typo tolerance when the token has >= 4 letters
    if tok.len() >= 4 {
        let max_d = if tok.len() >= 7 { 2 } else { 1 };
        let mut best = 0;
        for pal in text.split(|c: char| !c.is_alphanumeric()) {
            if pal.len() < 3 || pal.len().abs_diff(tok.len()) > max_d {
                continue;
            }
            if let Some(d) = bounded_distance(tok, pal, max_d) {
                let s = if d == 1 { 72 } else { 42 };
                if s > best {
                    best = s;
                }
            }
        }
        return best;
    }
    0
}

fn score_app(app: &AppIndex, q: &str, tokens: &[&str], eq: Option<&Equivalence>) -> i32 {
    let mut score = 0i32;

    // 1. Direct Windows equivalent (placed first with its explanation)
    if let Some(e) = eq
        && let Some(pos) = e
            .apps
            .iter()
            .position(|id| id.eq_ignore_ascii_case(&app.id))
    {
        score += 1200 - (pos as i32) * 80;
    }

    // 2. Exact match on name or ID
    let id_low = app.id.to_ascii_lowercase();
    let short_id = id_low.rsplit('.').next().unwrap_or(&id_low);
    if app.p_name == q || id_low == q || short_id == q {
        score += 1500;
    } else if app.p_name.starts_with(q) {
        score += 750;
    }

    // 3. Per-token score across name, summary, and keywords
    let mut all_match = true;
    let mut sum_toks = 0i32;
    for &t in tokens {
        let s_nom = score_field(&app.p_name, t);
        let s_id = if short_id == t {
            220
        } else if short_id.starts_with(t) {
            130
        } else if id_low.contains(t) {
            50
        } else {
            0
        };
        let s_res = score_field(&app.p_summary, t) / 3;
        let s_kw = score_field(&app.p_kw, t) / 4;
        let best = (s_nom * 3).max(s_id * 2).max(s_res).max(s_kw);
        if best == 0 {
            all_match = false;
        } else {
            sum_toks += best;
            // Boost if matched in more than one field
            if s_nom > 0 && s_res > 0 {
                sum_toks += 25;
            }
        }
    }

    if all_match && !tokens.is_empty() {
        score += sum_toks;
    } else if score == 0 {
        return 0;
    }

    // 4. Honest tiebreakers: verified, Flatpak before Nix, real popularity if available
    if app.verified {
        score += 45;
    }
    if app.origin != "nix" {
        score += 20;
    }
    if app.popularity > 0 {
        // Smooth logarithmic scale: never overrides an exact match or a clear prefix
        score += ((app.popularity as f64).ln_1p() * 8.0).min(110.0) as i32;
    }
    score
}

/// Fast search (< 30 ms) across the full catalog + local Nix programs.
pub fn search(
    catalog: &[AppIndex],
    nix_apps: &[AppIndex],
    query: &str,
    origin: &str, // "all" | "flathub" | "nix"
    verified_only: bool,
    limit: usize,
) -> SearchResult {
    let t0 = Instant::now();
    let q_orig = query.trim();
    let q_pleg = fold(q_orig);
    if q_pleg.is_empty() {
        return SearchResult {
            q: q_orig.into(),
            corrected: None,
            equivalence: None,
            items: Vec::new(),
            total: 0,
            nix_total: 0,
            ms: t0.elapsed().as_secs_f64() * 1000.0,
        };
    }

    let corrected_str = correct_typo(&q_pleg);
    let q_effective = corrected_str.unwrap_or(&q_pleg);
    let eq = search_equivalence(q_effective).or_else(|| search_equivalence(&q_pleg));
    let tokens: Vec<&str> = q_effective.split_whitespace().collect();

    let mut hits_cat: Vec<(i32, usize)> = Vec::new();
    let mut hits_nix: Vec<(i32, usize)> = Vec::new();

    if origin != "nix" {
        for (i, app) in catalog.iter().enumerate() {
            if verified_only && !app.verified {
                continue;
            }
            let s = score_app(app, q_effective, &tokens, eq.as_ref());
            if s > 0 {
                hits_cat.push((s, i));
            }
        }
    }

    if origin != "flathub" && !verified_only {
        for (i, app) in nix_apps.iter().enumerate() {
            let s = score_app(app, q_effective, &tokens, eq.as_ref());
            if s > 0 {
                hits_nix.push((s, i));
            }
        }
    }

    let nix_total = hits_nix.len();
    let mut combined: Vec<(i32, bool, usize)> = Vec::with_capacity(hits_cat.len() + hits_nix.len());
    for (s, i) in hits_cat {
        combined.push((s, false, i));
    }
    for (s, i) in hits_nix {
        combined.push((s, true, i));
    }
    combined.sort_unstable_by(|a, b| {
        b.0.cmp(&a.0).then_with(|| {
            let na = if a.1 {
                &nix_apps[a.2].name
            } else {
                &catalog[a.2].name
            };
            let nb = if b.1 {
                &nix_apps[b.2].name
            } else {
                &catalog[b.2].name
            };
            na.cmp(nb)
        })
    });

    let total = combined.len();
    let cap = limit.clamp(1, 200);
    let mut items = Vec::with_capacity(total.min(cap));
    let mut seen = HashSet::new();
    for (_, is_nix, idx) in combined {
        let app = if is_nix {
            &nix_apps[idx]
        } else {
            &catalog[idx]
        };
        if !seen.insert(app.id.as_str()) {
            continue;
        }
        let note = eq.as_ref().and_then(|e| {
            e.apps
                .iter()
                .any(|id| id.eq_ignore_ascii_case(&app.id))
                .then(|| e.explanation.to_string())
        });
        items.push(app.to_card(note));
        if items.len() >= cap {
            break;
        }
    }

    let equivalence = eq.map(|e| InfoEquivalence {
        title: e.title_windows.into(),
        explanation: e.explanation.into(),
        included_app: e.included.map(|(a, _)| a.into()),
        name_included: e.included.map(|(_, n)| n.into()),
    });

    SearchResult {
        q: q_orig.into(),
        corrected: corrected_str.map(str::to_string),
        equivalence,
        items,
        total,
        nix_total,
        ms: (t0.elapsed().as_secs_f64() * 10000.0).round() / 10.0,
    }
}

/// Finds similar apps by shared categories and words (without inventing data).
pub fn similar(catalog: &[AppIndex], app: &AppIndex, limit: usize) -> Vec<AppCard> {
    let my_cats: HashSet<&str> = app.categories.iter().map(String::as_str).collect();
    let my_pals: HashSet<&str> = app
        .p_kw
        .split_whitespace()
        .filter(|w| w.len() >= 4)
        .take(12)
        .collect();
    let mut punt: Vec<(i32, usize)> = Vec::new();
    for (i, other) in catalog.iter().enumerate() {
        if other.id == app.id {
            continue;
        }
        let mut s = 0i32;
        if !app.category.is_empty() && other.category == app.category {
            s += 40;
        }
        for c in &other.categories {
            if my_cats.contains(c.as_str()) {
                s += 25;
            }
        }
        if s == 0 {
            continue;
        }
        for w in other.p_kw.split_whitespace().take(16) {
            if my_pals.contains(w) {
                s += 10;
            }
        }
        if other.verified {
            s += 15;
        }
        if other.popularity > 0 {
            s += ((other.popularity as f64).ln_1p() * 4.0).min(40.0) as i32;
        }
        punt.push((s, i));
    }
    punt.sort_unstable_by_key(|a| std::cmp::Reverse(a.0));
    punt.truncate(limit);
    punt.into_iter()
        .map(|(_, i)| catalog[i].to_card(None))
        .collect()
}

/// Infers the likely app name from an installer filename (`.exe`/`.msi`/`.deb`/`.rpm`).
pub fn extract_file_query(file_name: &str) -> String {
    let base = file_name.rsplit('/').next().unwrap_or(file_name);
    let sin_ext = base.rsplit_once('.').map_or(base, |(a, _)| a);
    let mut clean: Vec<String> = Vec::new();
    let noise = [
        "setup",
        "installer",
        "install",
        "win",
        "win32",
        "win64",
        "x64",
        "x86",
        "amd64",
        "arm64",
        "i386",
        "i686",
        "linux",
        "ubuntu",
        "debian",
        "fedora",
        "rhel",
        "el8",
        "el9",
        "portable",
        "official",
        "full",
        "free",
        "trial",
        "online",
        "web",
        "release",
        "final",
        "latest",
        "stable",
        "es",
        "en",
        "es-es",
        "en-us",
        "adobe",
        "microsoft",
    ];
    // Split basic CamelCase (e.g. "PhotoshopSetup" -> "Photoshop Setup")
    let mut separated = String::with_capacity(sin_ext.len() + 8);
    let chars: Vec<char> = sin_ext.chars().collect();
    for (idx, &ch) in chars.iter().enumerate() {
        if idx > 0 && ch.is_uppercase() && chars[idx - 1].is_lowercase() {
            separated.push(' ');
        }
        if ch.is_alphanumeric() {
            separated.push(ch);
        } else {
            separated.push(' ');
        }
    }
    for tok in fold(&separated).split_whitespace() {
        if tok.len() <= 1 || noise.contains(&tok) {
            continue;
        }
        if tok.chars().all(|c| c.is_ascii_digit()) {
            break;
        }
        if tok.starts_with('v') && tok[1..].chars().all(|c| c.is_ascii_digit()) {
            break;
        }
        clean.push(tok.to_string());
        if clean.len() >= 2 {
            break;
        }
    }
    clean.join(" ")
}
