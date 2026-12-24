//! What Nako is asked as a companion: save and search a memory, focus for a while, write a letter, organize
//! Downloads, show its corner. Runs first because almost everything starts with words that already meant something else.
// untranslated: from here
use crate::{
    Now, Phrase, V,
    time::{When, duration, when},
};
use serde_json::json;

const NOTES: &[&str] = &["anota", "apunta", "nota", "toma nota", "note"];

/// What follows word `i`, as typed, without leading articles or prepositions
fn from(f: &Phrase, i: usize) -> String {
    let j = i + f.p[i.min(f.p.len())..]
        .iter()
        .take_while(|w| {
            matches!(
                w.n.as_str(),
                "el" | "la"
                    | "los"
                    | "las"
                    | "mi"
                    | "mis"
                    | "de"
                    | "del"
                    | "lo"
                    | "que"
                    | "the"
                    | "my"
                    | "about"
                    | "that"
                    | "a"
                    | "al"
                    | "para"
                    | "to"
                    | "for"
            )
        })
        .count();
    f.p[j.min(f.p.len())..]
        .iter()
        .map(|w| w.how.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

/// First entry the sentence starts with, in word count
fn input(f: &Phrase, which: &[&str]) -> Option<usize> {
    which
        .iter()
        .filter(|c| f.starts(&[c]))
        .map(|c| c.split(' ').count())
        .max()
}

fn uppercase(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|l| l.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

fn letter(f: &Phrase) -> Option<V> {
    // "tell the user I already bought bread"
    if let Some(i) = input(
        f,
        &[
            "dile a",
            "dile",
            "decirle a",
            "dejale dicho a",
            "tell",
            "cuentale a",
        ],
    ) && let Some(q) = f.p.iter().position(|w| {
        matches!(w.n.as_str(), "que" | "that") || w.how.ends_with(':') && w.how.len() > 1
    }) && q >= i
    {
        let upto = q + usize::from(f.p[q].how.ends_with(':'));
        let to: Vec<_> = f.p[i..upto]
            .iter()
            .map(|w| w.how.trim_end_matches(':'))
            .collect();
        if !to.is_empty() && to.len() <= 3 && q + 1 < f.p.len() {
            let text: Vec<_> = f.p[q + 1..].iter().map(|w| w.how.as_str()).collect();
            return Some(
                json!({"do": "bottle.write", "to": to.join(" "), "text": uppercase(&text.join(" "))}),
            );
        }
    }
    let letter = f.some(&[
        "carta", "cartas", "botella", "botellas", "cartita", "letter", "letters", "bottle",
        "bottles",
    ]);
    let message = f.some(&["mensaje", "mensajito", "message"]);
    let writes = f.starts(&[
        "escribe",
        "escribele",
        "escribir",
        "escribirle",
        "escribamos",
        "voy a escribir",
        "manda",
        "mandale",
        "mandar",
        "mandarle",
        "envia",
        "enviale",
        "enviar",
        "enviarle",
        "echa",
        "echar",
        "lanza",
        "lanzar",
        "deja",
        "dejale",
        "dejar",
        "dejarle",
        "nueva",
        "write",
        "send",
        "leave",
        "throw",
    ]);
    let to_someone = f.starts(&[
        "escribe a",
        "escribele a",
        "escribirle a",
        "escribe para",
        "write to",
    ]);
    if writes && (letter || message) || to_someone {
        let to =
            f.p.iter()
                .skip(1)
                .position(|w| matches!(w.n.as_str(), "a" | "al" | "para" | "to" | "for"))
                .map(|i| from(f, i + 2))
                .unwrap_or_default();
        let n = nakar_finder::index::fold(&to);
        let to = if ["mi", "yo", "futuro", "me", "myself", "future"]
            .iter()
            .any(|w| n.split(' ').any(|x| x == *w))
            || (to.is_empty() && f.some(&["para mi", "a mi", "to me"]))
        {
            "me".to_string()
        } else {
            to
        };
        return Some(json!({"do": "bottle.write", "to": to, "text": ""}));
    }
    (letter
        && f.p.len() <= 7
        && f.some(&[
            "lee",
            "leer",
            "leeme",
            "ver",
            "mira",
            "muestra",
            "muestrame",
            "ensename",
            "mis",
            "tengo",
            "hay",
            "llego",
            "llegado",
            "abre",
            "read",
            "show",
            "my",
        ])
        && !f.starts(&["abre la carta", "abre el", "busca", "buscar"]))
    .then(|| json!({"do": "bottle.show"}))
}

fn memory(f: &Phrase, a: &Now) -> Option<V> {
    if f.is(&[
        "que recuerdas",
        "que sabes",
        "que sabes de mi",
        "que te he contado",
        "que te he dicho",
        "que te conte",
        "tus recuerdos",
        "lo que recuerdas",
        "dime lo que recuerdas",
        "what do you remember",
        "what do you know",
    ]) {
        return Some(json!({"do": "memory.show"}));
    }
    if let Some(i) = input(
        f,
        &[
            "olvida",
            "olvidate de",
            "olvidate",
            "forget",
            "forget about",
        ],
    ) {
        let what = from(f, i);
        return (!what.is_empty()).then(|| json!({"do": "memory.remove", "text": what}));
    }
    if let Some(i) = input(
        f,
        &[
            "donde esta",
            "donde estan",
            "donde deje",
            "donde puse",
            "donde guarde",
            "donde tengo",
            "donde quedo",
            "donde quedaron",
            "donde aparque",
            "donde estacione",
            "donde he puesto",
            "donde he dejado",
            "sabes donde esta",
            "sabes donde estan",
            "sabes donde deje",
            "sabes donde puse",
            "que sabes de",
            "que sabes sobre",
            "que te dije de",
            "que te dije sobre",
            "que te conte de",
            "te acuerdas de",
            "te acuerdas donde",
            "te acuerdas",
            "recuerdas",
            "where is",
            "where are",
            "where's",
            "where did i put",
            "where did i leave",
            "what do you know about",
            "do you remember",
        ],
    ) {
        let what = from(f, i);
        return (!what.is_empty()).then(|| json!({"do": "memory.search", "text": what}));
    }
    // "what day is Ana's birthday" is not asking for today's date
    if let Some(i) = input(f, &["que dia es", "what day is", "que fecha es"])
        && !f.p[i..].is_empty()
        && !f.some(&["hoy", "manana", "it", "today", "tomorrow"])
    {
        return Some(json!({"do": "memory.search", "text": from(f, i)}));
    }
    let i = input(
        f,
        &[
            "recuerda que",
            "recuerda",
            "acuerdate que",
            "acuerdate de que",
            "acuerdate de",
            "memoriza",
            "memoriza que",
            "no olvides que",
            "no te olvides de que",
            "guarda que",
            "remember that",
            "remember",
        ],
    )?;
    // Plain "remember" only if sharing a fact ("remember: the wifi is…"); "remember to buy bread" is a reminder
    let count = f.p[i..].iter().any(|w| {
        matches!(
            w.n.as_str(),
            "es" | "esta"
                | "estan"
                | "son"
                | "era"
                | "deje"
                | "puse"
                | "guarde"
                | "llama"
                | "llaman"
                | "mide"
                | "cuesta"
                | "vive"
                | "usa"
                | "tiene"
                | "gusta"
                | "gustan"
                | "is"
                | "are"
                | "likes"
        )
    });
    let touches = f.some(&["tengo que", "hay que", "debo", "tenemos que", "i have to"]);
    if touches || !count && matches!(f.p[i - 1].n.as_str(), "recuerda" | "remember" | "de") {
        return None;
    }
    let mut p = f.p.clone();
    let c = when(&mut p, a);
    let ahead = p.get(i).is_some_and(|w| w.used);
    let with_hour = f.some(&["a las", "a la", "at"]);
    if let Some(c) = c
        && (!count || ahead || with_hour || matches!(c, When::Inside(_)))
    {
        return None;
    }
    // As-is: what is being told is not trimmed
    let what: Vec<_> = f.p[i..].iter().map(|w| w.how.as_str()).collect();
    let what = uppercase(&what.join(" "));
    (!what.is_empty()).then(|| json!({"do": "memory.save", "text": what}))
}

fn concentrate(f: &Phrase) -> Option<V> {
    let of_that = f.some(&[
        "estudiar",
        "estudio",
        "estudiando",
        "concentracion",
        "concentrarme",
        "concentrarnos",
        "concentrado",
        "concentrada",
        "concentrar",
        "pomodoro",
        "focus",
        "study",
        "studying",
    ]);
    if f.some(&[
        "cuanto he estudiado",
        "cuanto estudie",
        "cuanto llevo hoy",
        "how long did i study",
        "how much have i studied",
    ]) {
        return Some(json!({"do": "focus.today"}));
    }
    if f.is(&[
        "cuanto queda",
        "cuanto falta",
        "cuanto me queda",
        "cuanto nos queda",
        "cuanto tiempo queda",
        "how long left",
        "how much is left",
    ]) {
        return Some(json!({"do": "focus.show"}));
    }
    let ms = (0..f.p.len())
        .find_map(|i| duration(&f.p, i))
        .map_or(0, |d| d.0 * 1000);
    if f.is(&["descanso", "un descanso", "break"])
        || f.starts(&[
            "descansemos",
            "tomemos un descanso",
            "vamos a descansar",
            "take a break",
            "descanso de",
            "un descanso de",
            "voy a descansar",
        ])
    {
        return Some(json!({"do": "focus.pause", "ms": ms}));
    }
    if of_that
        && f.starts(&[
            "termina",
            "terminar",
            "termine",
            "acaba",
            "acabe",
            "para",
            "deja",
            "dejar",
            "sal",
            "quita",
            "cancela",
            "ya",
            "apaga",
            "desactiva",
            "stop",
            "end",
            "leave",
            "finish",
            "no quiero",
        ])
    {
        return Some(json!({"do": "focus", "on": false}));
    }
    let starts = f.starts(&[
        "estudiar",
        "estudiemos",
        "a estudiar",
        "voy a estudiar",
        "vamos a estudiar",
        "tengo que estudiar",
        "necesito estudiar",
        "concentrarme",
        "a concentrarse",
        "voy a concentrarme",
        "vamos a concentrarnos",
        "necesito concentrarme",
        "modo concentracion",
        "modo estudio",
        "concentracion",
        "pomodoro",
        "un pomodoro",
        "focus",
        "focus mode",
        "study",
        "let's study",
        "i want to study",
        "i want to focus",
    ]) || of_that
        && f.starts(&[
            "pon", "ponme", "activa", "empieza", "empezar", "inicia", "start", "ayudame",
            "ponte en",
        ])
        && f.some(&[
            "modo",
            "mode",
            "pomodoro",
            "a concentrarme",
            "a estudiar",
            "focus",
        ]);
    let job = ms > 0
        && f.starts(&[
            "trabajar",
            "voy a trabajar",
            "vamos a trabajar",
            "tengo que trabajar",
            "leer",
            "voy a leer",
            "vamos a leer",
            "work",
            "i want to work",
        ]);
    (starts || job).then(|| json!({"do": "focus", "on": true, "ms": ms}))
}

pub fn as_company(f: &Phrase, a: &Now) -> Option<V> {
    if f.starts(NOTES) {
        return None;
    }
    if let Some(v) = letter(f) {
        return Some(v);
    }
    if f.p.len() <= 8 {
        if f.some(&[
            "tu coleccion",
            "tus tesoros",
            "tu vitrina",
            "que has encontrado",
            "tus conchas",
            "tus perlas",
            "your collection",
            "your treasures",
        ]) {
            return Some(json!({"do": "nook", "tab": "showcase"}));
        }
        if f.some(&[
            "tu casa",
            "tu casita",
            "tu playa",
            "tu rincon",
            "tu playita",
            "your house",
            "your home",
            "your beach",
        ]) {
            return Some(json!({"do": "nook", "tab": "beach"}));
        }
        if f.some(&[
            "que copie",
            "lo que copie",
            "lo que he copiado",
            "que he copiado",
            "copie antes",
            "what did i copy",
            "clipboard history",
        ]) || f.is(&["portapapeles", "el portapapeles", "clipboard"])
        {
            return Some(json!({"do": "panel", "what": "clipboard"}));
        }
        if f.some(&["descargas", "downloads"]) {
            if f.some(&[
                "deshaz",
                "deshacer",
                "devuelve",
                "como estaba",
                "como estaban",
                "undo",
            ]) {
                return Some(json!({"do": "downloads", "what": "undo"}));
            }
            if f.some(&[
                "ordena",
                "ordenar",
                "ordename",
                "organiza",
                "organizar",
                "organizame",
                "limpia",
                "limpiar",
                "recoge",
                "arregla",
                "tidy",
                "clean",
                "sort",
                "organize",
            ]) {
                return Some(json!({"do": "downloads", "what": "sort"}));
            }
        }
        if f.some(&[
            "que me perdi",
            "que me he perdido",
            "me perdi algo",
            "que paso mientras",
            "que ha pasado mientras",
            "mientras no estaba",
            "ponme al dia",
            "que hay de nuevo",
            "alguna novedad",
            "what did i miss",
            "catch me up",
        ]) || f.is(&["novedades", "resumen"])
        {
            return Some(json!({"do": "summary"}));
        }
    }
    concentrate(f).or_else(|| memory(f, a))
}

/// A question nothing else could answer: it may have been mentioned before.
pub fn maybe(f: &Phrase) -> Option<V> {
    let i = input(
        f,
        &[
            "cual es",
            "cuales son",
            "cual era",
            "cuando es",
            "cuando era",
            "quien es",
            "quien era",
            "como se llama",
            "como se llamaba",
            "cuanto mide",
            "cuanto cuesta",
            "que talla",
            "que numero",
            "a que hora es",
            "en que",
            "donde",
            "what is",
            "what's",
            "when is",
            "who is",
            "where",
        ],
    )?;
    let what = from(f, i);
    (!what.is_empty()).then(|| json!({"do": "memory.search", "text": what, "doubt": true}))
}
