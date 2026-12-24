//! `nakar understand "…"`: turns a spoken or typed sentence into a command the desktop can run. Offline and no guessing: if
//! unrecognized, returns `{"do": "nothing"}`. Understanding only; execution lives in `base/Orders.qml`, which never runs free text.
// What people say, in both languages at once: not translated. untranslated: from here
mod company;
mod time;

use nakar_finder::{calc, index::fold};
use serde_json::{Value as V, json};
use time::{Now, When, Word, duration, number, season, when};

fn words(text: &str) -> Vec<Word> {
    text.split(|c: char| {
        c.is_whitespace() || matches!(c, ',' | ';' | '¿' | '?' | '¡' | '!' | '"' | '«' | '»')
    })
    .map(|w| w.trim_end_matches(['.', ':']))
    .filter(|w| !w.is_empty())
    .map(|w| Word {
        how: w.to_string(),
        n: fold(w),
        used: false,
    })
    .collect()
}

/// Said out of politeness or to address Nako; does not change the request.
fn without_ornaments(mut p: Vec<Word>) -> Vec<Word> {
    // Speaking fast, "pon" and "pongo" sound alike
    if p.len() > 1 && p[0].n == "pongo" {
        p[0].n = "pon".into();
    }
    const AHEAD: &[&[&str]] = &[
        &["oye"],
        &["hey"],
        &["ey"],
        &["ok"],
        &["okay"],
        &["nako"],
        &["nakar"],
        &["por", "favor"],
        &["porfa"],
        &["please"],
        &["me", "puedes"],
        &["puedes"],
        &["podrias"],
        &["me", "podrias"],
        &["quiero", "que"],
        &["necesito", "que"],
        &["quiero"],
        &["can", "you"],
        &["could", "you"],
    ];
    const BEHIND: &[&[&str]] = &[
        &["por", "favor"],
        &["porfa"],
        &["porfavor"],
        &["please"],
        &["nako"],
    ];
    let es = |p: &[Word], f: &[&str]| p.len() >= f.len() && p.iter().zip(f).all(|(a, b)| a.n == *b);
    while let Some(f) = AHEAD.iter().find(|f| es(&p, f)) {
        p.drain(..f.len());
    }
    while let Some(f) = BEHIND
        .iter()
        .find(|f| p.len() >= f.len() && es(&p[p.len() - f.len()..], f))
    {
        p.truncate(p.len() - f.len());
    }
    p
}

struct Phrase {
    p: Vec<Word>,
    /// Padded with spaces to match whole words: " pon el volumen al 40 "
    n: String,
}

impl Phrase {
    fn has(&self, which: &str) -> bool {
        self.n.contains(&format!(" {which} "))
    }
    fn some(&self, which: &[&str]) -> bool {
        which.iter().any(|c| self.has(c))
    }
    fn starts(&self, which: &[&str]) -> bool {
        which.iter().any(|c| self.n.starts_with(&format!(" {c} ")))
    }
    fn is(&self, which: &[&str]) -> bool {
        which.iter().any(|c| self.n.trim() == *c)
    }
    fn number(&self) -> Option<u32> {
        let i = self.p.iter().position(|w| {
            number(w.n.trim_end_matches('%')).is_some()
                && !matches!(w.n.as_str(), "un" | "una" | "a" | "an")
        })?;
        let n = number(self.p[i].n.trim_end_matches('%'))?;
        let sum = (n >= 20 && n % 10 == 0 && self.p.get(i + 1).is_some_and(|w| w.n == "y"))
            .then(|| self.p.get(i + 2).and_then(|w| number(&w.n)))
            .flatten()
            .filter(|u| *u < 10);
        Some(n + sum.unwrap_or(0))
    }
    /// What comes after one of these words, as typed and without leading articles
    fn after(&self, verbs: &[&str]) -> Option<String> {
        let i = self.p.iter().position(|w| verbs.contains(&w.n.as_str()))? + 1;
        let j = i + self.p[i..]
            .iter()
            .take_while(|w| {
                matches!(
                    w.n.as_str(),
                    "el" | "la"
                        | "los"
                        | "las"
                        | "mi"
                        | "mis"
                        | "the"
                        | "my"
                        | "app"
                        | "aplicacion"
                        | "programa"
                        | "de"
                )
            })
            .count();
        let s = self.p[j..]
            .iter()
            .map(|w| w.how.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        (!s.is_empty()).then_some(s)
    }
}

fn count(f: &Phrase) -> Option<V> {
    // "how many days until January 1"
    if f.some(&["faltan", "falta"]) && f.some(&["dias", "cuanto", "cuantos"]) {
        let i = f.p.iter().rposition(|w| w.n == "para")? + 1;
        let sin: Vec<&str> = f.p[i..]
            .iter()
            .map(|w| w.n.as_str())
            .filter(|w| *w != "el" && *w != "la")
            .collect();
        let day = match sin.join(" ").as_str() {
            "navidad" => "25 diciembre".to_string(),
            "ano nuevo" => "1 enero".to_string(),
            "halloween" => "31 octubre".to_string(),
            d => d.replace(" de ", " "),
        };
        let r = calc::evaluate(&format!("dias hasta {day}"))?;
        return Some(
            json!({"do": "calculate", "text": r.text, "detail": r.detail, "copy": r.copy}),
        );
    }
    let raw =
        f.p.iter()
            .map(|w| w.n.as_str())
            .collect::<Vec<_>>()
            .join(" ");
    let sin = [
        "cuanto es",
        "cuanto son",
        "cuanto da",
        "calcula",
        "convierte",
        "cuantos son",
        "what is",
        "how much is",
        "pasa",
    ]
    .iter()
    .find_map(|c| raw.strip_prefix(c));
    let requested = sin.is_some();
    let mut q = format!(" {} ", sin.unwrap_or(&raw).trim().trim_start_matches("el "));
    if !q.contains(|c: char| c.is_ascii_digit()) {
        q = format!(
            " {} ",
            q.split_whitespace()
                .map(|w| number(w).map_or(w.to_string(), |n| n.to_string()))
                .collect::<Vec<_>>()
                .join(" ")
        );
    }
    if !q.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    for (de, a) in [
        (" multiplicado por ", " * "),
        (" dividido entre ", " / "),
        (" dividido por ", " / "),
        (" por ciento de ", " % de "),
        (" por ciento ", " % "),
        (" times ", " * "),
        (" plus ", " + "),
        (" minus ", " - "),
        (" mas ", " + "),
        (" menos ", " - "),
        (" por ", " * "),
        (" x ", " * "),
        (" entre ", " / "),
        (" elevado a ", " ^ "),
        (" al cuadrado ", " ^2 "),
        (" raiz de ", " sqrt "),
        (" raiz cuadrada de ", " sqrt "),
    ] {
        q = q.replace(de, a);
    }
    let q = q.trim().replace(" %", "%");
    if !requested && !q.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '(' | '-' | 's')) {
        return None;
    }
    let r = calc::evaluate(&q)?;
    Some(json!({"do": "calculate", "text": r.text, "detail": r.detail, "copy": r.copy}))
}

fn moment(c: &When, a: &Now) -> V {
    match c {
        When::Inside(s) => json!({"inside": s * 1000}),
        When::Hour {
            hour,
            min,
            days,
            each,
        } => {
            json!({"hour": format!("{hour:02}:{min:02}"), "each": each, "at": season(a, *days, *hour, *min)})
        }
    }
}

/// What to remember: what remains after removing the verb and the time.
fn subject(p: &[Word], verbs: &[&str]) -> String {
    let remain: Vec<&Word> = p
        .iter()
        .filter(|w| !w.used && !verbs.contains(&w.n.as_str()))
        .collect();
    let spare = |w: &&&Word| {
        matches!(
            w.n.as_str(),
            "que"
                | "de"
                | "a"
                | "to"
                | "that"
                | "about"
                | "sobre"
                | "con"
                | "me"
                | "y"
                | "tengo"
                | "para"
        )
    };
    let i = remain
        .iter()
        .take_while(spare)
        .filter(|w| w.n != "tengo")
        .count()
        .min(remain.len());
    let mut j = remain.len();
    while j > i
        && matches!(
            remain[j - 1].n.as_str(),
            "a" | "el" | "la" | "para" | "de" | "y" | "que" | "los"
        )
    {
        j -= 1;
    }
    let s = remain[i..j]
        .iter()
        .map(|w| w.how.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let mut c = s.chars();
    c.next()
        .map(|l| l.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

fn from_weather(f: &Phrase, a: &Now) -> Option<V> {
    let deletes = f.some(&[
        "quita",
        "borra",
        "cancela",
        "elimina",
        "apaga",
        "desactiva",
        "cancel",
        "delete",
        "remove",
    ]);
    let alarm = f.some(&[
        "alarma",
        "alarmas",
        "despertador",
        "despiertame",
        "alarm",
        "wake",
    ]);
    let count = f.some(&[
        "temporizador",
        "temporizadores",
        "timer",
        "cronometra",
        "cuenta atras",
    ]);
    let remembers = f.some(&[
        "recuerdame",
        "recuerda",
        "recordarme",
        "recordar",
        "recordatorio",
        "recordatorios",
        "acuerdame",
        "avisame",
        "remind",
        "reminder",
    ]);
    if !(alarm || count || remembers) {
        return None;
    }
    if deletes {
        return Some(
            json!({"do": "time.remove", "what": if alarm { "alarmList" } else if count { "timerList" } else { "reminders" }}),
        );
    }
    let looks = f.starts(&[
        "que", "cuando", "cual", "cuales", "tengo", "hay", "cuanto", "dime", "muestra", "ver",
        "what", "when", "show",
    ]);
    if looks {
        return Some(
            json!({"do": "time.show", "what": if alarm { "alarmList" } else if count { "timerList" } else { "reminders" }}),
        );
    }
    let mut p = f.p.clone();
    if count {
        let (s, i, k) = (0..p.len()).find_map(|i| duration(&p, i).map(|(s, k)| (s, i, k)))?;
        p[i..i + k].iter_mut().for_each(|w| w.used = true);
        let name = subject(
            &p,
            &[
                "pon",
                "ponme",
                "pone",
                "inicia",
                "crea",
                "un",
                "una",
                "temporizador",
                "timer",
                "cuenta",
                "atras",
                "set",
                "a",
                "for",
                "start",
                "cronometra",
                "de",
                "en",
            ],
        );
        return Some(json!({"do": "timer", "ms": s * 1000, "name": name}));
    }
    let c = when(&mut p, a);
    if alarm {
        let name = subject(
            &p,
            &[
                "pon",
                "ponme",
                "pone",
                "crea",
                "activa",
                "una",
                "un",
                "la",
                "alarma",
                "despertador",
                "despiertame",
                "set",
                "an",
                "alarm",
                "wake",
                "me",
                "up",
                "for",
                "a",
            ],
        );
        return Some(match c {
            Some(When::Inside(s)) => {
                json!({"do": "timer", "ms": s * 1000, "name": name})
            }
            Some(c) => json!({"do": "alarm", "name": name, "when": moment(&c, a)}),
            None => json!({"do": "missing", "what": "hour", "to": "alarm"}),
        });
    }
    let text = subject(
        &p,
        &[
            "recuerdame",
            "recuerda",
            "recordarme",
            "recordar",
            "recordatorio",
            "acuerdame",
            "avisame",
            "cuando",
            "sean",
            "sea",
            "remind",
            "me",
            "reminder",
            "pon",
            "ponme",
            "un",
            "crea",
            "set",
        ],
    );
    Some(match c {
        Some(When::Inside(s)) if text.is_empty() => {
            json!({"do": "timer", "ms": s * 1000, "name": ""})
        }
        Some(c) => json!({"do": "reminder", "text": text, "when": moment(&c, a)}),
        None => json!({"do": "missing", "what": "when", "text": text, "to": "reminder"}),
    })
}

/// Turn on, turn off, or toggle depending on the verb; `None` if unspecified
fn yes_or_no(f: &Phrase) -> Option<bool> {
    if f.some(&[
        "apaga",
        "desactiva",
        "quita",
        "desconecta",
        "off",
        "disable",
        "apagar",
        "desactivar",
        "no",
        "sin",
    ]) {
        Some(false)
    } else if f.some(&[
        "enciende", "activa", "prende", "conecta", "on", "enable", "pon", "encender", "activar",
        "ponme",
    ]) {
        Some(true)
    } else {
        None
    }
}

fn from_machine(f: &Phrase) -> Option<V> {
    let level = |what: &str| {
        let raises = f.some(&[
            "sube", "subir", "subele", "aumenta", "mas", "up", "raise", "increase",
        ]);
        let low = f.some(&[
            "baja", "bajar", "bajale", "reduce", "menos", "down", "lower", "decrease",
        ]);
        let n = f.number().filter(|n| *n <= 100);
        if f.some(&["maximo", "tope", "max", "full"]) {
            return json!({"do": what, "a": 100});
        }
        if f.some(&["mitad", "half"]) {
            return json!({"do": what, "a": 50});
        }
        match (n, raises, low) {
            (Some(n), true, _) if f.has("un") || f.has("otro") => json!({"do": what, "more": n}),
            (Some(n), ..) => json!({"do": what, "a": n}),
            (None, true, _) => json!({"do": what, "more": 10}),
            (None, _, true) => json!({"do": what, "more": -10}),
            _ => json!({"do": format!("{what}.show")}),
        }
    };
    if f.some(&[
        "no molestar",
        "no me molestes",
        "do not disturb",
        "silencia los avisos",
        "silencia avisos",
        "silenciar avisos",
        "calla los avisos",
    ]) {
        let removes = f.some(&["quita", "desactiva", "apaga", "off", "disable"]);
        let ms = (0..f.p.len())
            .find_map(|i| duration(&f.p, i))
            .map_or(0, |d| d.0 * 1000);
        return Some(json!({"do": "notices.hush", "on": !removes, "ms": ms}));
    }
    if f.some(&["volumen", "sonido", "volume", "vol"]) && !f.some(&["ajustes", "configura"]) {
        if f.some(&["silencia", "quita", "apaga", "mute"]) {
            return Some(json!({"do": "silence", "on": true}));
        }
        return Some(level("volume"));
    }
    if f.some(&["silencio", "silencia", "silenciar", "mute", "mutea"]) {
        return Some(json!({"do": "silence", "on": true}));
    }
    if f.some(&["unmute", "desilencia", "activa el audio"]) {
        return Some(json!({"do": "silence", "on": false}));
    }
    if f.has("mas alto") || f.has("mas fuerte") || f.has("louder") {
        return Some(json!({"do": "volume", "more": 10}));
    }
    if f.has("mas bajo") || f.has("quieter") {
        return Some(json!({"do": "volume", "more": -10}));
    }
    if f.some(&["brillo", "brightness"]) {
        return Some(level("brightness"));
    }
    if f.some(&["microfono", "mic", "microphone"]) {
        return Some(json!({"do": "microphone", "on": yes_or_no(f)}));
    }
    if f.some(&["luz nocturna", "night light", "filtro azul"]) {
        return Some(json!({"do": "nightlight", "on": yes_or_no(f)}));
    }
    if f.some(&["wifi", "wi-fi", "internet"]) {
        return Some(match yes_or_no(f) {
            Some(on) if !f.starts(&["hay", "tengo", "que", "a"]) => {
                json!({"do": "wifi", "on": on})
            }
            _ => json!({"do": "wifi.show"}),
        });
    }
    if f.has("bluetooth") {
        return Some(yes_or_no(f).map_or(
            json!({"do": "settings", "at": "bluetooth"}),
            |on| json!({"do": "bluetooth", "on": on}),
        ));
    }
    if f.some(&["oscuro", "dark"]) {
        return Some(
            json!({"do": "mode", "a": if yes_or_no(f) == Some(false) { "light" } else { "dark" }}),
        );
    }
    if f.some(&["modo claro", "light mode"]) || f.is(&["claro", "light"]) {
        return Some(json!({"do": "mode", "a": "light"}));
    }
    if f.some(&["modo automatico", "modo auto", "auto mode"]) {
        return Some(json!({"do": "mode", "a": "auto"}));
    }
    if f.some(&[
        "graba la pantalla",
        "grabar pantalla",
        "grabar la pantalla",
        "graba pantalla",
        "record the screen",
        "record screen",
    ]) {
        return Some(json!({"do": "capture", "what": "record"}));
    }
    if f.some(&[
        "captura",
        "capturar",
        "pantallazo",
        "screenshot",
        "foto de la pantalla",
        "foto a la pantalla",
    ]) {
        let what = if f.some(&["ventana", "window"]) {
            "window"
        } else if f.some(&["pantalla", "completa", "screen", "todo"]) {
            "screen"
        } else {
            "zone"
        };
        return Some(json!({"do": "capture", "what": what}));
    }
    if f.some(&["bateria", "battery"]) {
        return Some(json!({"do": "battery"}));
    }
    if f.has("espacio") && f.some(&["disco", "queda", "tengo", "libre"]) || f.has("disk space") {
        return Some(json!({"do": "disk"}));
    }
    for (what, how) in [
        ("lock", &["bloquea", "bloquear", "lock"][..]),
        (
            "suspend",
            &[
                "suspende",
                "suspender",
                "suspend",
                "duerme el equipo",
                "duerme el computador",
            ],
        ),
        ("reboot", &["reinicia", "reiniciar", "restart", "reboot"]),
        (
            "logout",
            &[
                "cierra sesion",
                "cerrar sesion",
                "cierra la sesion",
                "log out",
                "logout",
            ],
        ),
    ] {
        if f.some(how) && !f.has("cancion") {
            return Some(json!({"do": "session", "what": what}));
        }
    }
    if f.some(&[
        "apaga",
        "apagar",
        "apagate",
        "shut down",
        "shutdown",
        "turn off",
    ]) && (f.p.len() == 1
        || f.some(&[
            "equipo",
            "computador",
            "computadora",
            "ordenador",
            "pc",
            "portatil",
            "laptop",
            "computer",
            "sistema",
        ]))
    {
        return Some(json!({"do": "session", "what": "shutdown"}));
    }
    None
}

fn of_music(f: &Phrase) -> Option<V> {
    if f.some(&[
        "siguiente",
        "next",
        "salta la cancion",
        "otra cancion",
        "pasa la cancion",
    ]) {
        return Some(json!({"do": "music", "what": "next"}));
    }
    if f.some(&["anterior", "previous", "cancion de antes"]) {
        return Some(json!({"do": "music", "what": "previous"}));
    }
    if f.is(&[
        "pausa",
        "pause",
        "para la musica",
        "pausa la musica",
        "quita la musica",
        "deten la musica",
        "stop the music",
        "deja de sonar",
    ]) {
        return Some(json!({"do": "music", "what": "pause"}));
    }
    if f.is(&[
        "play",
        "reproduce",
        "sigue",
        "continua",
        "pon musica",
        "ponme musica",
        "reproduce musica",
        "pon la musica",
        "sigue la musica",
        "reanuda",
        "play music",
    ]) {
        return Some(json!({"do": "music", "what": "resume"}));
    }
    if f.some(&[
        "que suena",
        "que esta sonando",
        "que cancion",
        "como se llama esta cancion",
        "quien canta",
        "what's playing",
        "what song",
    ]) {
        return Some(json!({"do": "music.show"}));
    }
    None
}

fn of_windows(f: &Phrase) -> Option<V> {
    let window = f.some(&["ventana", "ventanas", "esto", "window", "windows", "this"]);
    if f.some(&[
        "muestra el escritorio",
        "mostrar escritorio",
        "ensena el escritorio",
        "minimiza todo",
        "minimiza todas",
        "show desktop",
        "show the desktop",
    ]) || f.is(&["escritorio"])
    {
        return Some(json!({"do": "window", "what": "desktop"}));
    }
    if f.some(&["todas las ventanas", "vista general", "overview"]) || f.is(&["ventanas"]) {
        return Some(json!({"do": "window", "what": "preview"}));
    }
    let verb = |v: &[&str]| f.starts(v);
    if verb(&["maximiza", "maximizar", "maximize"]) {
        return Some(json!({"do": "window", "what": "maximize"}));
    }
    if verb(&["minimiza", "minimizar", "minimize"]) {
        return Some(json!({"do": "window", "what": "minimize"}));
    }
    if window && f.some(&["izquierda", "left"]) {
        return Some(json!({"do": "window", "what": "left"}));
    }
    if window && f.some(&["derecha", "right"]) {
        return Some(json!({"do": "window", "what": "right"}));
    }
    if verb(&["cierra", "cerrar", "close", "cierrame"]) {
        let what = f.after(&["cierra", "cerrar", "close", "cierrame"]);
        return Some(match what {
            Some(q)
                if matches!(
                    fold(&q).as_str(),
                    "todo" | "todas" | "ventanas" | "everything"
                ) =>
            {
                json!({"do": "window", "what": "close-all"})
            }
            Some(q)
                if !matches!(
                    fold(&q).as_str(),
                    "ventana" | "esta ventana" | "esto" | "window" | "this" | "this window" | "eso"
                ) =>
            {
                json!({"do": "app.close", "what": q})
            }
            _ => json!({"do": "window", "what": "close"}),
        });
    }
    None
}

/// Nako-only items: games, greetings, and tricks
fn de_nako(f: &Phrase) -> Option<V> {
    let g = |what: &str| Some(json!({"do": "nako", "what": what}));
    const GESTURES: &[(&str, &[&str])] = &[
        ("dance", &["baila", "bailar", "dance", "mueve el esqueleto"]),
        ("skip", &["salta", "brinca", "jump"]),
        (
            "wave",
            &[
                "una ola",
                "haz una ola",
                "trae una ola",
                "trae el mar",
                "surfea",
                "a surfear",
                "surf",
                "make a wave",
                "bring the sea",
            ],
        ),
        (
            "fish",
            &[
                "pesca",
                "pesca algo",
                "vamos a pescar",
                "fish",
                "go fishing",
            ],
        ),
        (
            "beach",
            &[
                "a la playa",
                "vamos a la playa",
                "toma el sol",
                "relajate",
                "go to the beach",
                "sunbathe",
            ],
        ),
        (
            "castle",
            &[
                "haz un castillo",
                "un castillo de arena",
                "build a sandcastle",
                "sandcastle",
            ],
        ),
        (
            "sleep",
            &["duerme", "duermete", "a dormir", "go to sleep", "sleep"],
        ),
        ("awaken", &["despierta", "despiertate", "wake up"]),
        ("come", &["ven", "ven aqui", "ven aca", "come here"]),
        (
            "hide",
            &[
                "escondete",
                "vete",
                "largate",
                "hide",
                "go away",
                "desaparece",
            ],
        ),
        (
            "wander",
            &[
                "pasea",
                "sal a pasear",
                "camina",
                "date una vuelta",
                "go for a walk",
                "walk",
            ],
        ),
        ("greet", &["saluda", "saludame", "wave"]),
        (
            "color",
            &[
                "cambia de color",
                "cambiate de color",
                "otro color",
                "change color",
            ],
        ),
        ("joke", &["chiste", "chistes", "hazme reir", "joke"]),
        (
            "coin",
            &[
                "moneda",
                "cara o cruz",
                "cara o sello",
                "flip a coin",
                "coin",
            ],
        ),
        (
            "review",
            &[
                "revisa mi codigo",
                "revisa mi pr",
                "revisa la pr",
                "revisa mis pr",
                "review my code",
                "review my pr",
                "review the pr",
            ],
        ),
        (
            "github",
            &[
                "github",
                "mis pr",
                "que pr",
                "mis prs",
                "pull request",
                "pull requests",
                "my prs",
                "alguna pr",
                "prs",
            ],
        ),
        ("given", &["dado", "dados", "roll a dice", "dice"]),
        (
            "play",
            &[
                "juega",
                "jugamos",
                "me aburro",
                "estoy aburrido",
                "estoy aburrida",
                "juguemos",
                "jugar",
                "let's play",
            ],
        ),
        ("love-you", &["te quiero", "te amo", "love you"]),
        ("thanks", &["gracias", "thanks", "thank you"]),
        ("sorry", &["perdon", "lo siento", "sorry"]),
        ("ugly", &["feo", "tonto", "inutil", "ugly", "stupid"]),
        (
            "cute",
            &[
                "lindo",
                "bonito",
                "guapo",
                "hermoso",
                "cute",
                "good boy",
                "buen chico",
            ],
        ),
        (
            "who",
            &[
                "quien eres",
                "como te llamas",
                "que eres",
                "who are you",
                "what's your name",
            ],
        ),
        (
            "how-are-you",
            &["como estas", "que tal", "como te va", "how are you"],
        ),
        (
            "help",
            &[
                "que puedes hacer",
                "que sabes hacer",
                "ayuda",
                "ayudame",
                "help",
                "what can you do",
            ],
        ),
        ("nights", &["buenas noches", "good night"]),
        ("days", &["buenos dias", "good morning"]),
        ("afternoons", &["buenas tardes", "good afternoon"]),
        (
            "goodbye",
            &["adios", "chao", "hasta luego", "bye", "nos vemos"],
        ),
        ("hello", &["hola", "ola", "buenas", "holi", "hello", "hi"]),
    ];
    if f.starts(&["ponte", "pontela", "wear"]) {
        for (thing, how) in [
            ("wool_hat", &["gorro", "gorrito", "beanie"][..]),
            ("christmas_hat", &["navidad", "santa", "christmas"]),
            ("glasses", &["gafas", "lentes", "glasses", "sunglasses"]),
            ("umbrella", &["paraguas", "sombrilla", "umbrella"]),
            ("scarf", &["bufanda", "scarf"]),
            (
                "headphones",
                &["auriculares", "audifonos", "cascos", "headphones"],
            ),
            ("pumpkin", &["calabaza", "pumpkin"]),
        ] {
            if f.some(how) && !(thing == "wool_hat" && f.some(&["navidad", "santa"])) {
                return Some(json!({"do": "nako", "what": "wear", "thing": thing}));
            }
        }
    }
    // In a long sentence, one of these words alone is rarely what is being asked
    let short = f.p.len() <= 6;
    GESTURES
        .iter()
        .find(|(_, c)| short && f.some(c))
        .and_then(|(q, _)| g(q))
}

pub fn understand(text: &str, a: &Now) -> V {
    let p = without_ornaments(words(&text.chars().take(400).collect::<String>()));
    if p.is_empty() {
        return json!({"do": if text.trim().is_empty() { "nothing" } else { "call" }});
    }
    let f = Phrase {
        n: format!(
            " {} ",
            p.iter().map(|w| w.n.as_str()).collect::<Vec<_>>().join(" ")
        ),
        p,
    };

    if let Some(v) = company::as_company(&f, a) {
        return v;
    }
    if f.starts(&["anota", "apunta", "nota", "toma nota", "escribe", "note"]) {
        let what = f
            .after(&["anota", "apunta", "nota", "escribe", "note"])
            .map(|t| t.strip_prefix("que ").map(str::to_string).unwrap_or(t));
        return what.map_or(
            json!({"do": "missing", "what": "note", "to": "note"}),
            |t| json!({"do": "note", "text": t}),
        );
    }
    if let Some(v) = from_weather(&f, a) {
        return v;
    }
    if f.is(&[
        "para", "basta", "ya", "callate", "silencio", "stop", "ya basta", "calla",
    ]) {
        return json!({"do": "stop"});
    }
    if f.some(&[
        "que hora es",
        "que hora tienes",
        "la hora",
        "what time is it",
    ]) || f.is(&["hora"])
    {
        return json!({"do": "hour"});
    }
    if f.some(&[
        "que dia es",
        "que fecha es",
        "a cuanto estamos",
        "la fecha",
        "what day is it",
    ]) {
        return json!({"do": "date"});
    }
    if f.starts(&["busca", "buscar", "buscame", "search", "find", "encuentra"]) {
        let what = f
            .after(&["busca", "buscar", "buscame", "search", "find", "encuentra"])
            .unwrap_or_default();
        let web = [
            " en internet",
            " en google",
            " en la web",
            " online",
            " on the web",
        ]
        .iter()
        .find_map(|s| {
            let n = what.to_lowercase();
            n.ends_with(s).then(|| {
                what.chars()
                    .take(what.chars().count() - s.chars().count())
                    .collect::<String>()
            })
        });
        return match web {
            Some(q) => json!({"do": "web", "what": q}),
            None => json!({"do": "search", "what": what}),
        };
    }
    if f.some(&["moneda", "dado", "dados"])
        && let Some(v) = de_nako(&f)
    {
        return v;
    }
    // "open sound settings" is opening something, even though it mentions sound
    let opens = &[
        "abre", "abrir", "abreme", "lanza", "ejecuta", "open", "launch",
    ];
    if f.starts(opens) {
        let what = f.after(opens).unwrap_or_default();
        let n = fold(&what);
        for (panel, how) in [
            ("clipboard", "portapapeles"),
            ("emojis", "emojis"),
            ("control", "centro de control"),
            ("today", "avisos"),
            ("today", "notificaciones"),
            ("session", "menu de apagado"),
        ] {
            if n == how {
                return json!({"do": "panel", "what": panel});
            }
        }
        if n.starts_with("carpeta ") {
            let what = what.split_once(' ').map_or("", |c| c.1);
            return json!({"do": "folder", "what": what.strip_prefix("de ").unwrap_or(what)});
        }
        if let Some(at) = n
            .strip_prefix("ajustes de ")
            .or_else(|| n.strip_prefix("configuracion de "))
        {
            return json!({"do": "settings", "at": at.trim_start_matches("la ").trim_start_matches("el ")});
        }
        return json!({"do": "app.open", "what": what});
    }
    if let Some(v) = of_windows(&f)
        .or_else(|| of_music(&f))
        .or_else(|| from_machine(&f))
        .or_else(|| count(&f))
        .or_else(|| de_nako(&f))
    {
        return v;
    }
    if f.some(&[
        "cambia el fondo",
        "cambia de fondo",
        "otro fondo",
        "change the wallpaper",
    ]) {
        return json!({"do": "background"});
    }
    // With its article: La Paz, Los Ángeles
    if f.starts(&["vivo en", "mi ciudad es", "i live in"])
        && let Some(i) =
            f.p.iter()
                .position(|w| matches!(w.n.as_str(), "en" | "es" | "in"))
        && i + 1 < f.p.len()
    {
        let what: Vec<_> = f.p[i + 1..].iter().map(|w| w.how.as_str()).collect();
        return json!({"do": "weather.place", "what": what.join(" ")});
    }
    if f.some(&[
        "clima",
        "que tiempo hace",
        "que tiempo hara",
        "el tiempo",
        "va a llover",
        "llovera",
        "paraguas hoy",
        "temperatura hace",
        "hace frio",
        "hace calor",
        "weather",
        "rain",
    ]) {
        return json!({"do": "weather", "morning": f.some(&["manana", "tomorrow"]), "rain": f.some(&["llover", "llovera", "paraguas", "rain"])});
    }
    if let Some(v) = company::maybe(&f) {
        return v;
    }
    for v in ["pon", "ponme", "inicia", "start"] {
        if f.starts(&[v])
            && let Some(what) = f.after(&[v])
        {
            return json!({"do": "app.open", "what": what, "doubt": true});
        }
    }
    json!({"do": "nothing", "text": f.p.iter().map(|w| w.how.as_str()).collect::<Vec<_>>().join(" ")})
}

pub fn main(args: &[String]) -> i32 {
    if args.is_empty() {
        eprintln!("Usage: nakar understand SENTENCE");
        return 2;
    }
    println!("{}", understand(&args.join(" "), &Now::from_machine()));
    0
}

#[cfg(test)]
mod tests;
