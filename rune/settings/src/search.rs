//! The search: what each page has, with the everyday words it is asked with. The same entries as components/Nakar/Index/Search.js; the looking is done in Blood.
use crate::{App, words::say};
use std::sync::OnceLock;

struct Entry { page: &'static str, at: &'static str, title: &'static str, about: &'static str, need: &'static str, tags: &'static str }
const fn e(page: &'static str, at: &'static str, title: &'static str, about: &'static str, need: &'static str, tags: &'static str) -> Entry { Entry { page, at, title, about, need, tags } }
pub struct Hit { pub page: &'static str, pub at: &'static str, pub name: String }

const ENTRIES: &[Entry] = &[
    e("network", "wifi", "Wi‑Fi networks & connect", "Join a network, hidden network, forget, or share via QR", "", "wifi wi-fi internet inalambrico conectar red oculta qr compartir clave medida prioridad senal wireless network"),
    e("network", "diagnostic", "Why don't I have internet", "Step-by-step check of adapter, router, IP, and DNS", "", "no tengo internet sin internet no carga pagina falla wifi router comprobar problema conexion offline"),
    e("network", "cable", "Wired connection", "Cable status, link speed, IP and MAC address", "", "cable ethernet lan ip ipv4 ipv6 mac puerta enlace wired"),
    e("network", "vpn", "Private network (VPN)", "Import VPN files and toggle tunnels", "", "vpn wireguard openvpn conf ovpn tunel trabajo privacidad red"),
    e("network", "dns", "DNS servers", "Automatic, Cloudflare, Quad9, Google, or manual", "", "dns nombres dominio cloudflare 1.1.1.1 quad9 google"),
    e("network", "proxy", "Network proxy", "Manual or automatic file", "", "proxy http https socks pac empresa"),
    e("network", "airplane", "Airplane mode", "Turn off all wireless connections at once", "", "modo avion apagar wifi bluetooth vuelo airplane"),
    e("bluetooth", "list", "Bluetooth & accessories", "Connect headphones, speakers, mouse, or controller", "bluetooth", "bluetooth auriculares cascos audifonos raton mando emparejar vincular visible headphones"),
    e("screens", "monitors", "Resolution, scale & displays", "Arrange displays, refresh rate, rotation, and primary screen", "", "pantalla se ve borrosa borrosa nitida resolucion escala zoom dpi grande pequeno monitor duplicar extender girar rotar hz hercios frecuencia principal display screen"),
    e("screens", "lighting", "Night light & schedule", "Warmer colors at night to reduce eye strain", "", "luz nocturna calida amarilla filtro azul ojos noche horario descansar vista night light"),
    e("screens", "brightness", "Screen brightness", "Adjust screen brightness", "brightness", "brillo oscura brillante claridad luz pantalla brightness"),
    e("sound", "outputs", "Speakers, headphones, and volume", "Choose audio output, adjust volume, and test channels", "", "no se oye sin sonido mudo silencio volumen altavoces parlantes auriculares cascos audio probar izquierdo derecho amplificar sound speaker volume"),
    e("sound", "inputs", "Microphone & voice test", "Choose microphone, input gain, and test level", "", "no me oyen microfono micro voz llamada discord grabar nivel probar mic input"),
    e("sound", "apps", "Volume by app", "Adjust volume for each app individually", "", "volumen aplicacion programa mezclador navegador musica juego mixer"),
    e("themes", "", "Themes with preview", "Look inside a theme before using it", "", "tema aspecto estilo marea diseno cambiar vista previa theme"),
    e("themes", "create", "Create a theme", "Choose color, wallpaper, font, windows, and Nako with live preview", "", "crear tema nuevo creador color colores paleta acento letra esquinas ventanas nako disenar"),
    e("themes", "import", "Import theme", "Open a .nakartheme file to add it to your themes", "", "importar tema archivo nakartheme compartir instalar"),
    e("appearance", "mode", "Light, dark, or automatic mode", "Switch light and dark colors on a schedule", "", "modo oscuro negro claro blanco noche dia automatico dark light"),
    e("appearance", "background", "Wallpaper & slideshow", "Pick an image, video, or automatic wallpaper slideshow", "", "fondo pantalla wallpaper imagen foto video rotar cambiar automatico"),
    e("appearance", "lyrics", "Text size", "Make text larger or more compact system-wide", "", "letra mas grande texto grande fuente tipografia leer pequena tamano font size"),
    e("appearance", "lock", "Lock screen and screensaver", "How the screen looks when locked and what is seen while nobody is there", "", "pantalla de bloqueo bloquear salvapantallas protector reposo nadie reloj"),
    e("appearance", "cursor", "Cursor & pointer", "Pointer theme and size", "", "cursor puntero flecha raton grande tamano pointer"),
    e("appearance", "effects", "Animations & transparency", "Animation speed, glass effect, and light mode", "", "animaciones transparencia cristal desenfoque borroso rendimiento ligero lento rapido effects"),
    e("desktop", "bar", "Top bar & zones", "Position, size, auto-hide, and zone actions", "", "barra panel arriba abajo ocultar zonas reloj control inicio topbar"),
    e("desktop", "dock", "App dock", "Position, size, auto-hide, and running apps", "", "dock barra tareas iconos abajo izquierda derecha"),
    e("themes", "widgets", "Desktop widgets", "Choose which themes show each widget and arrange them", "", "widgets widget complementos reloj calendario notas musica cartas consola escritorio fondo"),
    e("mascot", "look", "Desktop mascot", "Nako appearance, size, color, and smooth or pixel style", "", "mascota nako cangrejo color aspecto pixel suave tamano pet"),
    e("mascot", "temper", "Nako personality", "Name, chattiness, appearances, tricks, and birthday", "", "mascota nako cangrejo nombre habla salidas travesuras ropa disfraz sonidos cumpleanos"),
    e("mascot", "escucharte", "Talking to Nako and microphone", "Download speech recognition, Meta+H shortcut, wake word, and microphone", "", "mascota nako escuchar oido microfono hablar dictar nombre wake meta+h voice"),
    e("mascot", "sound", "How Nako sounds", "Talking sound, pitch, volume and little noises", "", "mascota nako sonido hablar escribir burbujas robot charla cristal ruido volumen silencio callar"),
    e("mascot", "voice", "Nako reading aloud", "Choose voice, pitch, speed, custom voice, or voice service", "", "mascota nako voz voces piper tono rapidez elevenlabs openai tts hablar"),
    e("mascot", "accounts", "Nako’s accounts (agent and GitHub)", "Connect Claude, Codex, or another command and GitHub PR alerts", "", "mascota nako cuentas agente ia claude codex ollama github pr pull request gh"),
    e("mascot", "notices", "Nako alerts and breaks", "Break reminders, battery, network, music, and late hours", "", "mascota nako recordatorios descansos pausas avisos bateria disco red dispositivos descargas actualizaciones musica tarde"),
    e("windows", "mosaic", "Tiling & snap edges", "Tile windows by dragging and edge snap zone", "", "mosaico tiling dividir pantalla mitad arrastrar bordes iman snap"),
    e("windows", "corners", "Hot corners", "What happens when you move the pointer to each screen corner", "", "esquinas activas borde raton vista general mostrar escritorio hot corners"),
    e("windows", "desktops", "Virtual desktops", "Number of desktops, rows, and names", "", "escritorios virtuales espacios trabajo workspaces filas"),
    e("windows", "behavior", "Focus & titlebar", "Focus follows mouse, titlebar double-click, and placement", "", "enfoque foco doble clic minimizar maximizar arrastrar ventanas focus"),
    e("notifications", "dnd", "Do not disturb & schedule", "Mute alerts manually, on a schedule, or in fullscreen", "", "no molestar silenciar avisos notificaciones horario dormir juego pantalla completa dnd"),
    e("notifications", "apps", "Per-app notifications", "Choose which apps can show alerts or play sounds", "", "notificaciones aplicacion programa silenciar chat correo notifications"),
    e("input", "keyboard", "Keyboard, layouts & Compose", "Layouts, key repeat, Num Lock, and Compose key", "", "teclado distribucion espanol latinoamerica ingles enie tildes repeticion numlock compose keyboard"),
    e("input", "mouse", "Mouse & sensitivity", "Pointer speed, flat acceleration, left-handed, and scroll wheel", "", "raton mouse velocidad sensibilidad dpi aceleracion plana juegos zurdo rueda natural"),
    e("input", "touchpad", "Touchpad", "Tap to click, disable while typing, and scrolling", "touchpad", "panel tactil touchpad portatil tocar clic dos dedos desplazamiento natural"),
    e("input", "touch", "Touchscreen & tablet", "Touchscreen and drawing tablet options", "", "pantalla tactil lapiz tableta grafica dibujo wacom tablet"),
    e("shortcuts", "list", "Keyboard shortcuts", "Search by keypress, change combos, and resolve conflicts", "", "atajos teclado combinacion teclas tecla windows meta shortcut choque"),
    e("shortcuts", "own", "Create custom shortcut", "Assign a key combination to any app or command", "", "atajo propio nuevo comando lanzar abrir programa custom shortcut"),
    e("apps", "defaults", "Default apps", "Browser, email, photos, PDF, music, video, and folders", "", "predeterminadas por defecto navegador correo pdf fotos videos musica abrir con defaults"),
    e("apps", "start", "Startup apps", "Enable, pause, or add startup apps", "", "iniciar sesion arranque automatico autostart encender programas startup"),
    e("apps", "flatpak", "App permissions", "Control network, file, and camera access, and uninstall apps", "", "flatpak permisos privacidad internet carpeta desinstalar quitar borrar aplicacion permissions"),
    e("power", "battery", "Battery, charge limit, and 24 h usage", "Health, cycle count, usage chart, and charge limit", "battery", "bateria pila dura poco salud desgaste ciclos limite carga 80 grafica consumo battery"),
    e("power", "profile", "Power profile", "Power saver, balanced, or high performance", "", "perfil energia ahorro rendimiento equilibrado consumo ventilador power"),
    e("power", "suspension", "Screen, sleep & lid", "When to turn off the screen, suspend, or handle lid close", "", "suspender dormir apagar pantalla tapa cerrar portatil bloqueo inactividad sleep lid"),
    e("storage", "usage", "What's using storage", "Breakdown by documents, photos, videos, downloads, and apps", "", "almacenamiento espacio disco lleno gb ocupado categorias donde esta storage disk"),
    e("storage", "cleanup", "Safe cleanup", "Empty Trash, thumbnail caches, and old versions", "", "limpiar liberar espacio papelera cache miniaturas basura versiones viejas trash clean"),
    e("storage", "disks", "Drives & health", "Temperature, wear, and drive status", "", "discos ssd nvme duro salud smart temperatura estado drives"),
    e("printers", "list", "Printers & queue", "Add printer, set default, pause, and print test page", "", "impresora imprimir papel cups cola trabajo pagina prueba escaner printer"),
    e("datetime", "clock", "Date, time, and time zone", "Time zone, automatic sync, 24-hour clock, and first day", "", "hora fecha reloj zona horaria bogota madrid 24 horas am pm lunes domingo date time timezone"),
    e("datetime", "language", "Language & region", "System language, metric units, and date format", "", "idioma lenguaje espanol ingles region formato fecha metrico moneda language locale"),
    e("account", "profile", "Your photo & display name", "Change your photo and display name", "", "cuenta perfil foto avatar nombre usuario account"),
    e("account", "password", "Change password", "Update your sign-in password", "", "cambiar contrasena clave password pin seguridad"),
    e("account", "fingerprint", "Fingerprint", "Enroll or remove fingerprints for unlocking", "fingerprint", "huella dactilar dedo biometria desbloquear lector fingerprint"),
    e("account", "people", "Other people on this computer", "View, add, or remove user accounts", "", "usuarios personas invitado crear cuenta familia administrador users"),
    e("privacy", "sensores", "Camera, microphone & location", "See what uses them now and manage access", "", "privacidad camara webcam microfono ubicacion gps quien usa espiando privacy camera"),
    e("privacy", "recent", "Recent files history", "Enable or clear the list of recently opened files", "", "recientes historial archivos borrar limpiar rastro recent"),
    e("privacy", "lock", "Automatic screen lock", "Lock timeout and password on wake", "", "bloqueo pantalla bloquear automaticamente suspender candado lock"),
    e("accessibility", "vision", "Zoom & large text", "Zoom the screen, enlarge text, and reduce motion", "", "accesibilidad lupa zoom texto grande letra reducir movimiento mareo accessibility"),
    e("accessibility", "keyboard", "Slow keys, bounce keys & screen reader", "Typing assistance, visual alerts, and screen reader", "", "teclas lentas pegajosas rebote lector pantalla orca avisos visuales parpadeo"),
    e("system", "versions", "Updates & previous versions", "View installed versions, see what changed, and roll back", "", "actualizaciones actualizar versiones generaciones nixos volver atras rollback anterior cambios updates"),
    e("system", "create", "Tools to create themes and programs", "T3 Code, Claude Code, Codex and the programming languages", "", "crear programar desarrollo herramientas agentes ia claude codex t3 code bun node rust tema temas developer"),
    e("about", "machine", "About this computer", "Model, processor, memory, graphics, OS, and computer name", "", "acerca de equipo especificaciones procesador cpu ram memoria grafica gpu modelo sistema kernel nombre about"),
    e("about", "diagnostic", "Diagnostics & clean report", "Check system services and copy a privacy-safe report", "", "diagnostico informe soporte ayuda copiar error sin datos personales fallo diagnostics"),
    // One row of a page
    e("screens", "scale", "Scale", "", "", "pantalla borrosa borroso letra pequena grande zoom nitidez blurry small text size escala"),
    e("screens", "mode", "Resolution & refresh rate", "", "", "pantalla borrosa resolucion hz frecuencia fluidez monitor refresh hertz"),
    e("screens", "rotation", "Rotation", "", "", "pantalla girar vertical rotar giro portrait"),
    e("screens", "primary", "Primary display", "", "", "pantalla monitor principal barra dock main"),
    e("screens", "night", "Night light", "", "", "luz nocturna azul noche calida ojos vista cansada blue eyes"),
    e("sound", "boost", "Allow volume above 100%", "", "", "sonido volumen bajo se oye poco amplificar louder boost"),
    e("sound", "test", "Test speakers", "", "", "sonido probar altavoces izquierda derecha"),
];
/// Everything as the search in Blood reads it, in the person's language. The pages themselves go after the entries.
fn lines() -> &'static str {
    static ALL: OnceLock<String> = OnceLock::new();
    ALL.get_or_init(|| ENTRIES.iter().map(|e| (e.title, e.about, e.tags)).chain(crate::pages::PAGES.iter().map(|p| (p.name, "", "")))
        .map(|(t, a, g)| format!("{}\t{}\t{g}\n", say(t), if a.is_empty() { String::new() } else { say(a) })).collect())
}

/// The best first, without what this computer does not have.
pub fn query(s: &App) -> Vec<Hit> {
    let mut out: Vec<Hit> = vec![];
    for i in crate::blood::find(&s.query.text, lines(), 24) {
        let h = match ENTRIES.get(i) {
            Some(e) if s.has(e.need) => Hit { page: e.page, at: e.at, name: say(e.title) },
            Some(_) => continue,
            None => { let p = &crate::pages::PAGES[i - ENTRIES.len()]; if !s.has(p.id) { continue; } Hit { page: p.id, at: "", name: say(p.name) } }
        };
        if !out.iter().any(|o| o.name == h.name) { out.push(h); }
    }
    out.truncate(8);
    out
}
/// Small letters and no accents, to look inside a list.
pub fn fold(s: &str) -> String {
    s.to_lowercase().chars().map(|c| match c {
        'á' | 'à' | 'ä' | 'â' => 'a', 'é' | 'è' | 'ê' => 'e', 'í' | 'ì' => 'i', 'ó' | 'ò' | 'ö' => 'o', 'ú' | 'ù' | 'ü' => 'u', 'ñ' => 'n', _ => c,
    }).collect()
}

/// Other names a page is opened with (`nakar app settings wifi`), in English and in Spanish.
const ALIASES: &[(&str, &str)] = &[
    ("home", "startup"), ("start", "startup"), ("wifi", "network:wifi"), ("internet", "network:diagnostic"), ("vpn", "network:vpn"), ("dns", "network:dns"),
    ("proxy", "network:proxy"), ("airplane", "network:airplane"), ("bt", "bluetooth"), ("screen", "screens"), ("monitors", "screens:monitors"),
    ("brightness", "screens:brightness"), ("night", "screens:lighting"), ("audio", "sound"), ("volume", "sound:outputs"), ("microphone", "sound:inputs"),
    ("theme", "themes"), ("background", "appearance:background"), ("cursor", "appearance:cursor"), ("screensaver", "appearance:lock"), ("bar", "desktop:bar"),
    ("dock", "desktop:dock"), ("widgets", "themes:widgets"), ("nako", "mascot"), ("crab", "mascot"), ("rests", "mascot:notices"), ("reminders", "mascot:notices"),
    ("mosaic", "windows:mosaic"), ("corners", "windows:corners"), ("desktops", "windows:desktops"), ("notices", "notifications"), ("keyboard", "input:keyboard"),
    ("mouse", "input:mouse"), ("touchpad", "input:touchpad"), ("apps", "apps"), ("flatpak", "apps:flatpak"), ("battery", "power:battery"), ("space", "storage"),
    ("disks", "storage:disks"), ("cleanup", "storage:cleanup"), ("printer", "printers"), ("language", "datetime:language"), ("date", "datetime:clock"),
    ("accounts", "account"), ("user", "account"), ("password", "account:password"), ("fingerprint", "account:fingerprint"), ("lock", "privacy:lock"),
    ("magnifier", "accessibility:vision"), ("updates", "system:versions"), ("versions", "system:versions"), ("nixos", "system:versions"), ("machine", "about:machine"),
    ("diagnostic", "about:diagnostic"), ("avion", "network:airplane"), ("pantalla", "screens"), ("monitores", "screens:monitors"), ("brillo", "screens:brightness"),
    ("noche", "screens:lighting"), ("volumen", "sound:outputs"), ("microfono", "sound:inputs"), ("tema", "themes"), ("fondo", "appearance:background"),
    ("barra", "desktop:bar"), ("cangrejo", "mascot"), ("descansos", "mascot:notices"), ("recordatorios", "mascot:notices"), ("mosaico", "windows:mosaic"),
    ("esquinas", "windows:corners"), ("escritorios", "windows:desktops"), ("avisos", "notifications"), ("teclado", "input:keyboard"), ("raton", "input:mouse"),
    ("aplicaciones", "apps"), ("bateria", "power:battery"), ("espacio", "storage"), ("discos", "storage:disks"), ("limpieza", "storage:cleanup"),
    ("impresora", "printers"), ("idioma", "datetime:language"), ("fecha", "datetime:clock"), ("cuentas", "account"), ("usuario", "account"),
    ("clave", "account:password"), ("contrasena", "account:password"), ("huella", "account:fingerprint"), ("bloqueo", "privacy:lock"), ("lupa", "accessibility:vision"),
    ("actualizaciones", "system:versions"), ("versiones", "system:versions"), ("equipo", "about:machine"), ("diagnostico", "about:diagnostic"), ("red", "network"),
    ("bluetooth", "bluetooth"), ("pantallas", "screens"), ("sonido", "sound"), ("temas", "themes"), ("mascota", "mascot"), ("apariencia", "appearance"),
    ("escritorio", "desktop"), ("ventanas", "windows"), ("notificaciones", "notifications"), ("entrada", "input"), ("atajos", "shortcuts"), ("energia", "power"),
    ("almacenamiento", "storage"), ("impresoras", "printers"), ("hora", "datetime"), ("cuenta", "account"), ("privacidad", "privacy"), ("accesibilidad", "accessibility"),
    ("sistema", "system"), ("acerca", "about"),
];
/// "network:wifi" → the page and the card to show.
pub fn target(raw: &str) -> Option<(&'static str, String)> {
    let raw = raw.trim().to_lowercase();
    let other = |s: &str| ALIASES.iter().find(|(a, _)| *a == s).map(|(_, to)| (*to).to_owned());
    let raw = other(&raw).unwrap_or(raw);
    let (page, at) = raw.split_once(':').unwrap_or((&raw, ""));
    let to = if crate::pages::PAGES.iter().any(|p| p.id == page) { page.to_owned() } else { other(page)? };
    let (page, or) = to.split_once(':').unwrap_or((&to, ""));
    Some((crate::pages::PAGES.iter().find(|p| p.id == page)?.id, if at.is_empty() { or } else { at }.to_owned()))
}
/// Some things share a card.
pub fn card(page: &str, at: &str) -> String {
    match (page, at) {
        ("network", "diagnostic") => "airplane", ("network", "proxy") => "dns", ("appearance", "cursor") => "lyrics", ("appearance", "effects") => "mode",
        _ => at,
    }.to_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_a_page_is_opened_with() {
        assert_eq!(super::target("wifi"), Some(("network", "wifi".into())));
        assert_eq!(super::target("Pantalla"), Some(("screens", String::new())));
        assert_eq!(super::target("sound:apps"), Some(("sound", "apps".into())));
        assert_eq!(super::target("nothing"), None);
    }
}
