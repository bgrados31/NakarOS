//! The search: what each page has, with the everyday words it is asked with. The same idea as components/Nakar/Index/Search.js.
use crate::words::say;

pub struct Entry { pub page: &'static str, pub row: &'static str, pub name: &'static str, tags: &'static str }
const fn e(page: &'static str, row: &'static str, name: &'static str, tags: &'static str) -> Entry { Entry { page, row, name, tags } }

const ENTRIES: &[Entry] = &[
    e("screens", "scale", "Scale", "pantalla borrosa borroso letra pequena grande zoom nitidez blurry small text size escala"),
    e("screens", "mode", "Resolution & refresh rate", "pantalla borrosa resolucion hz frecuencia fluidez monitor refresh hertz"),
    e("screens", "rotation", "Rotation", "pantalla girar vertical rotar giro portrait"),
    e("screens", "primary", "Primary display", "pantalla monitor principal barra dock main"),
    e("screens", "brightness", "Brightness", "pantalla brillo oscura clara luz dim"),
    e("screens", "night", "Night light", "luz nocturna azul noche calida ojos vista cansada blue eyes"),
    e("sound", "outputs", "Audio outputs", "sonido altavoces auriculares volumen no se oye no suena headphones speakers"),
    e("sound", "inputs", "Microphone & inputs", "sonido microfono no me oyen voz grabar mic"),
    e("sound", "boost", "Allow volume above 100%", "sonido volumen bajo se oye poco amplificar louder boost"),
    e("sound", "test", "Test speakers", "sonido probar altavoces izquierda derecha"),
    e("sound", "apps", "Volume by app", "sonido volumen aplicacion juego navegador mixer mezclador"),
];
const STOP: &[&str] = &["a", "al", "con", "como", "de", "del", "el", "en", "es", "esta", "la", "las", "le", "lo", "los", "me", "mi", "para", "por", "que", "se", "si", "su", "un", "una", "y", "o", "ya", "the", "to", "of", "in", "on", "for", "my", "is", "ve", "no"];

pub fn fold(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c {
        'á' | 'à' | 'ä' | 'â' => 'a', 'é' | 'è' | 'ê' => 'e', 'í' | 'ì' => 'i', 'ó' | 'ò' | 'ö' => 'o', 'ú' | 'ù' | 'ü' => 'u', 'ñ' => 'n', _ => c,
    }).collect()
}

/// (page, row, what it says), the best first. Pages count too.
pub fn query(raw: &str) -> Vec<(&'static str, &'static str, String)> {
    let whole = fold(raw);
    let mut want: Vec<&str> = whole.split_whitespace().filter(|w| !STOP.contains(w)).collect();
    if want.is_empty() { want = whole.split_whitespace().collect(); }
    if want.is_empty() { return vec![]; }
    let mark = |name: &str, tags: &str| -> usize {
        let name = fold(name);
        want.iter().map(|w| if name.split_whitespace().any(|n| n.starts_with(w)) { 5 }
            else if tags.split_whitespace().any(|t| t.starts_with(w)) { 3 } else { 0 }).sum()
    };
    let mut out: Vec<(usize, &'static str, &'static str, String)> = ENTRIES.iter()
        .map(|e| { let n = say(e.name); (mark(&n, e.tags), e.page, e.row, n) })
        .chain(crate::pages::PAGES.iter().map(|p| { let n = say(p.name); (mark(&n, ""), p.id, "", n) }))
        .filter(|(m, ..)| *m > 0).collect();
    out.sort_by_key(|(m, ..)| std::cmp::Reverse(*m));
    out.truncate(7);
    out.into_iter().map(|(_, p, r, n)| (p, r, n)).collect()
}
