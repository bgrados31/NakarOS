.pragma library

// Separate module from settings because launcher search also uses it.

// Settings search with everyday phrases and synonyms.

var STOP = {
    a: 1, al: 1, con: 1, como: 1, de: 1, del: 1, el: 1, ella: 1, en: 1, es: 1, esta: 1,
    la: 1, las: 1, le: 1, lo: 1, los: 1, me: 1, mi: 1, mis: 1, para: 1, pero: 1, por: 1,
    que: 1, se: 1, si: 1, su: 1, un: 1, una: 1, unas: 1, unos: 1, y: 1, o: 1, ya: 1, muy: 1,
    the: 1, to: 1, of: 1, in: 1, on: 1, for: 1, my: 1, is: 1, not: 1
};

function entries() {
    return [
        // 1. Red
        { page: "network", anchor: "wifi", title: qsTr("Wi‑Fi networks & connect"), desc: qsTr("Join a network, hidden network, forget, or share via QR"), tags: "wifi wi-fi internet inalambrico conectar red oculta qr compartir clave medida prioridad senal wireless network" }, // untranslated
        { page: "network", anchor: "diagnostic", title: qsTr("Why don't I have internet"), desc: qsTr("Step-by-step check of adapter, router, IP, and DNS"), tags: "no tengo internet sin internet no carga pagina falla wifi router comprobar problema conexion offline" }, // untranslated
        { page: "network", anchor: "cable", title: qsTr("Wired connection"), desc: qsTr("Cable status, link speed, IP and MAC address"), tags: "cable ethernet lan ip ipv4 ipv6 mac puerta enlace wired" }, // untranslated
        { page: "network", anchor: "vpn", title: qsTr("Private network (VPN)"), desc: qsTr("Import VPN files and toggle tunnels"), tags: "vpn wireguard openvpn conf ovpn tunel trabajo privacidad red" }, // untranslated
        { page: "network", anchor: "dns", title: qsTr("DNS servers"), desc: qsTr("Automatic, Cloudflare, Quad9, Google, or manual"), tags: "dns nombres dominio cloudflare 1.1.1.1 quad9 google" }, // untranslated
        { page: "network", anchor: "proxy", title: qsTr("Network proxy"), desc: qsTr("Manual or automatic file"), tags: "proxy http https socks pac empresa" }, // untranslated
        { page: "network", anchor: "airplane", title: qsTr("Airplane mode"), desc: qsTr("Turn off all wireless connections at once"), tags: "modo avion apagar wifi bluetooth vuelo airplane" }, // untranslated

        // 2. Bluetooth
        { page: "bluetooth", anchor: "list", title: qsTr("Bluetooth & accessories"), desc: qsTr("Connect headphones, speakers, mouse, or controller"), need: "bluetooth", tags: "bluetooth auriculares cascos audifonos raton mando emparejar vincular visible headphones" }, // untranslated

        // 3. Pantallas
        { page: "screens", anchor: "monitors", title: qsTr("Resolution, scale & displays"), desc: qsTr("Arrange displays, refresh rate, rotation, and primary screen"), tags: "pantalla se ve borrosa borrosa nitida resolucion escala zoom dpi grande pequeno monitor duplicar extender girar rotar hz hercios frecuencia principal display screen" }, // untranslated
        { page: "screens", anchor: "lighting", title: qsTr("Night light & schedule"), desc: qsTr("Warmer colors at night to reduce eye strain"), tags: "luz nocturna calida amarilla filtro azul ojos noche horario descansar vista night light" }, // untranslated
        { page: "screens", anchor: "brightness", title: qsTr("Screen brightness"), desc: qsTr("Adjust screen brightness"), need: "brightness", tags: "brillo oscura brillante claridad luz pantalla brightness" }, // untranslated

        // 4. Sonido
        { page: "sound", anchor: "outputs", title: qsTr("Speakers, headphones, and volume"), desc: qsTr("Choose audio output, adjust volume, and test channels"), tags: "no se oye sin sonido mudo silencio volumen altavoces parlantes auriculares cascos audio probar izquierdo derecho amplificar sound speaker volume" }, // untranslated
        { page: "sound", anchor: "inputs", title: qsTr("Microphone & voice test"), desc: qsTr("Choose microphone, input gain, and test level"), tags: "no me oyen microfono micro voz llamada discord grabar nivel probar mic input" }, // untranslated
        { page: "sound", anchor: "apps", title: qsTr("Volume by app"), desc: qsTr("Adjust volume for each app individually"), tags: "volumen aplicacion programa mezclador navegador musica juego mixer" }, // untranslated

        // 5. Apariencia
        { page: "themes", anchor: "", title: qsTr("Themes with preview"), desc: qsTr("Look inside a theme before using it"), tags: "tema aspecto estilo marea diseno cambiar vista previa theme" }, // untranslated
        { page: "themes", anchor: "create", title: qsTr("Create a theme"), desc: qsTr("Choose color, wallpaper, font, windows, and Nako with live preview"), tags: "crear tema nuevo creador color colores paleta acento letra esquinas ventanas nako disenar" }, // untranslated
        { page: "themes", anchor: "import", title: qsTr("Import theme"), desc: qsTr("Open a .nakartheme file to add it to your themes"), tags: "importar tema archivo nakartheme compartir instalar" }, // untranslated
        { page: "appearance", anchor: "mode", title: qsTr("Light, dark, or automatic mode"), desc: qsTr("Switch light and dark colors on a schedule"), tags: "modo oscuro negro claro blanco noche dia automatico dark light" }, // untranslated
        { page: "appearance", anchor: "background", title: qsTr("Wallpaper & slideshow"), desc: qsTr("Pick an image, video, or automatic wallpaper slideshow"), tags: "fondo pantalla wallpaper imagen foto video rotar cambiar automatico" }, // untranslated
        { page: "appearance", anchor: "lyrics", title: qsTr("Text size"), desc: qsTr("Make text larger or more compact system-wide"), tags: "letra mas grande texto grande fuente tipografia leer pequena tamano font size" }, // untranslated
        { page: "appearance", anchor: "lock", title: qsTr("Lock screen and screensaver"), desc: qsTr("How the screen looks when locked and what is seen while nobody is there"), tags: "pantalla de bloqueo bloquear salvapantallas protector reposo nadie reloj" }, // untranslated
        { page: "appearance", anchor: "cursor", title: qsTr("Cursor & pointer"), desc: qsTr("Pointer theme and size"), tags: "cursor puntero flecha raton grande tamano pointer" }, // untranslated
        { page: "appearance", anchor: "effects", title: qsTr("Animations & transparency"), desc: qsTr("Animation speed, glass effect, and light mode"), tags: "animaciones transparencia cristal desenfoque borroso rendimiento ligero lento rapido effects" }, // untranslated

        // 6. Desktop and bar
        { page: "desktop", anchor: "bar", title: qsTr("Top bar & zones"), desc: qsTr("Position, size, auto-hide, and zone actions"), tags: "barra panel arriba abajo ocultar zonas reloj control inicio topbar" }, // untranslated
        { page: "desktop", anchor: "dock", title: qsTr("App dock"), desc: qsTr("Position, size, auto-hide, and running apps"), tags: "dock barra tareas iconos abajo izquierda derecha" }, // untranslated
        { page: "themes", anchor: "widgets", title: qsTr("Desktop widgets"), desc: qsTr("Choose which themes show each widget and arrange them"), tags: "widgets widget complementos reloj calendario notas musica cartas consola escritorio fondo" }, // untranslated
        { page: "mascot", anchor: "look", title: qsTr("Desktop mascot"), desc: qsTr("Nako appearance, size, color, and smooth or pixel style"), tags: "mascota nako cangrejo color aspecto pixel suave tamano pet" }, // untranslated
        { page: "mascot", anchor: "temper", title: qsTr("Nako personality"), desc: qsTr("Name, chattiness, appearances, tricks, and birthday"), tags: "mascota nako cangrejo nombre habla salidas travesuras ropa disfraz sonidos cumpleanos" }, // untranslated
        { page: "mascot", anchor: "escucharte", title: qsTr("Talking to Nako and microphone"), desc: qsTr("Download speech recognition, Meta+H shortcut, wake word, and microphone"), tags: "mascota nako escuchar oido microfono hablar dictar nombre wake meta+h voice" }, // untranslated
        { page: "mascot", anchor: "sound", title: qsTr("How Nako sounds"), desc: qsTr("Talking sound, pitch, volume and little noises"), tags: "mascota nako sonido hablar escribir burbujas robot charla cristal ruido volumen silencio callar" }, // untranslated
        { page: "mascot", anchor: "voice", title: qsTr("Nako reading aloud"), desc: qsTr("Choose voice, pitch, speed, custom voice, or voice service"), tags: "mascota nako voz voces piper tono rapidez elevenlabs openai tts hablar" }, // untranslated
        { page: "mascot", anchor: "accounts", title: qsTr("Nako’s accounts (agent and GitHub)"), desc: qsTr("Connect Claude, Codex, or another command and GitHub PR alerts"), tags: "mascota nako cuentas agente ia claude codex ollama github pr pull request gh" }, // untranslated
        { page: "mascot", anchor: "notices", title: qsTr("Nako alerts and breaks"), desc: qsTr("Break reminders, battery, network, music, and late hours"), tags: "mascota nako recordatorios descansos pausas avisos bateria disco red dispositivos descargas actualizaciones musica tarde" }, // untranslated

        // 7. Windows and desktops
        { page: "windows", anchor: "mosaic", title: qsTr("Tiling & snap edges"), desc: qsTr("Tile windows by dragging and edge snap zone"), tags: "mosaico tiling dividir pantalla mitad arrastrar bordes iman snap" }, // untranslated
        { page: "windows", anchor: "corners", title: qsTr("Hot corners"), desc: qsTr("What happens when you move the pointer to each screen corner"), tags: "esquinas activas borde raton vista general mostrar escritorio hot corners" }, // untranslated
        { page: "windows", anchor: "desktops", title: qsTr("Virtual desktops"), desc: qsTr("Number of desktops, rows, and names"), tags: "escritorios virtuales espacios trabajo workspaces filas" }, // untranslated
        { page: "windows", anchor: "behavior", title: qsTr("Focus & titlebar"), desc: qsTr("Focus follows mouse, titlebar double-click, and placement"), tags: "enfoque foco doble clic minimizar maximizar arrastrar ventanas focus" }, // untranslated

        // 8. Notificaciones
        { page: "notifications", anchor: "dnd", title: qsTr("Do not disturb & schedule"), desc: qsTr("Mute alerts manually, on a schedule, or in fullscreen"), tags: "no molestar silenciar avisos notificaciones horario dormir juego pantalla completa dnd" }, // untranslated
        { page: "notifications", anchor: "apps", title: qsTr("Per-app notifications"), desc: qsTr("Choose which apps can show alerts or play sounds"), tags: "notificaciones aplicacion programa silenciar chat correo notifications" }, // untranslated

        // 9. Input
        { page: "input", anchor: "keyboard", title: qsTr("Keyboard, layouts & Compose"), desc: qsTr("Layouts, key repeat, Num Lock, and Compose key"), tags: "teclado distribucion espanol latinoamerica ingles enie tildes repeticion numlock compose keyboard" }, // untranslated
        { page: "input", anchor: "mouse", title: qsTr("Mouse & sensitivity"), desc: qsTr("Pointer speed, flat acceleration, left-handed, and scroll wheel"), tags: "raton mouse velocidad sensibilidad dpi aceleracion plana juegos zurdo rueda natural" }, // untranslated
        { page: "input", anchor: "touchpad", title: qsTr("Touchpad"), desc: qsTr("Tap to click, disable while typing, and scrolling"), need: "touchpad", tags: "panel tactil touchpad portatil tocar clic dos dedos desplazamiento natural" }, // untranslated
        { page: "input", anchor: "touch", title: qsTr("Touchscreen & tablet"), desc: qsTr("Touchscreen and drawing tablet options"), tags: "pantalla tactil lapiz tableta grafica dibujo wacom tablet" }, // untranslated

        // 10. Atajos
        { page: "shortcuts", anchor: "list", title: qsTr("Keyboard shortcuts"), desc: qsTr("Search by keypress, change combos, and resolve conflicts"), tags: "atajos teclado combinacion teclas tecla windows meta shortcut choque" }, // untranslated
        { page: "shortcuts", anchor: "own", title: qsTr("Create custom shortcut"), desc: qsTr("Assign a key combination to any app or command"), tags: "atajo propio nuevo comando lanzar abrir programa custom shortcut" }, // untranslated

        // 11. Aplicaciones
        { page: "apps", anchor: "defaults", title: qsTr("Default apps"), desc: qsTr("Browser, email, photos, PDF, music, video, and folders"), tags: "predeterminadas por defecto navegador correo pdf fotos videos musica abrir con defaults" }, // untranslated
        { page: "apps", anchor: "start", title: qsTr("Startup apps"), desc: qsTr("Enable, pause, or add startup apps"), tags: "iniciar sesion arranque automatico autostart encender programas startup" }, // untranslated
        { page: "apps", anchor: "flatpak", title: qsTr("App permissions"), desc: qsTr("Control network, file, and camera access, and uninstall apps"), tags: "flatpak permisos privacidad internet carpeta desinstalar quitar borrar aplicacion permissions" }, // untranslated

        // 12. Power
        { page: "power", anchor: "battery", title: qsTr("Battery, charge limit, and 24 h usage"), desc: qsTr("Health, cycle count, usage chart, and charge limit"), need: "battery", tags: "bateria pila dura poco salud desgaste ciclos limite carga 80 grafica consumo battery" }, // untranslated
        { page: "power", anchor: "profile", title: qsTr("Power profile"), desc: qsTr("Power saver, balanced, or high performance"), tags: "perfil energia ahorro rendimiento equilibrado consumo ventilador power" }, // untranslated
        { page: "power", anchor: "suspension", title: qsTr("Screen, sleep & lid"), desc: qsTr("When to turn off the screen, suspend, or handle lid close"), tags: "suspender dormir apagar pantalla tapa cerrar portatil bloqueo inactividad sleep lid" }, // untranslated

        // 13. Almacenamiento
        { page: "storage", anchor: "usage", title: qsTr("What's using storage"), desc: qsTr("Breakdown by documents, photos, videos, downloads, and apps"), tags: "almacenamiento espacio disco lleno gb ocupado categorias donde esta storage disk" }, // untranslated
        { page: "storage", anchor: "cleanup", title: qsTr("Safe cleanup"), desc: qsTr("Empty Trash, thumbnail caches, and old versions"), tags: "limpiar liberar espacio papelera cache miniaturas basura versiones viejas trash clean" }, // untranslated
        { page: "storage", anchor: "disks", title: qsTr("Drives & health"), desc: qsTr("Temperature, wear, and drive status"), tags: "discos ssd nvme duro salud smart temperatura estado drives" }, // untranslated

        // 14. Impresoras
        { page: "printers", anchor: "list", title: qsTr("Printers & queue"), desc: qsTr("Add printer, set default, pause, and print test page"), tags: "impresora imprimir papel cups cola trabajo pagina prueba escaner printer" }, // untranslated

        // 15. Fecha, hora e idioma
        { page: "datetime", anchor: "clock", title: qsTr("Date, time, and time zone"), desc: qsTr("Time zone, automatic sync, 24-hour clock, and first day"), tags: "hora fecha reloj zona horaria bogota madrid 24 horas am pm lunes domingo date time timezone" }, // untranslated
        { page: "datetime", anchor: "language", title: qsTr("Language & region"), desc: qsTr("System language, metric units, and date format"), tags: "idioma lenguaje espanol ingles region formato fecha metrico moneda language locale" }, // untranslated

        // 16. Cuentas
        { page: "account", anchor: "profile", title: qsTr("Your photo & display name"), desc: qsTr("Change your photo and display name"), tags: "cuenta perfil foto avatar nombre usuario account" }, // untranslated
        { page: "account", anchor: "password", title: qsTr("Change password"), desc: qsTr("Update your sign-in password"), tags: "cambiar contrasena clave password pin seguridad" }, // untranslated
        { page: "account", anchor: "fingerprint", title: qsTr("Fingerprint"), desc: qsTr("Enroll or remove fingerprints for unlocking"), need: "fingerprint", tags: "huella dactilar dedo biometria desbloquear lector fingerprint" }, // untranslated
        { page: "account", anchor: "people", title: qsTr("Other people on this computer"), desc: qsTr("View, add, or remove user accounts"), tags: "usuarios personas invitado crear cuenta familia administrador users" }, // untranslated

        // 17. Privacidad
        { page: "privacy", anchor: "sensores", title: qsTr("Camera, microphone & location"), desc: qsTr("See what uses them now and manage access"), tags: "privacidad camara webcam microfono ubicacion gps quien usa espiando privacy camera" }, // untranslated
        { page: "privacy", anchor: "recent", title: qsTr("Recent files history"), desc: qsTr("Enable or clear the list of recently opened files"), tags: "recientes historial archivos borrar limpiar rastro recent" }, // untranslated
        { page: "privacy", anchor: "lock", title: qsTr("Automatic screen lock"), desc: qsTr("Lock timeout and password on wake"), tags: "bloqueo pantalla bloquear automaticamente suspender candado lock" }, // untranslated

        // 18. Accesibilidad
        { page: "accessibility", anchor: "vision", title: qsTr("Zoom & large text"), desc: qsTr("Zoom the screen, enlarge text, and reduce motion"), tags: "accesibilidad lupa zoom texto grande letra reducir movimiento mareo accessibility" }, // untranslated
        { page: "accessibility", anchor: "keyboard", title: qsTr("Slow keys, bounce keys & screen reader"), desc: qsTr("Typing assistance, visual alerts, and screen reader"), tags: "teclas lentas pegajosas rebote lector pantalla orca avisos visuales parpadeo" }, // untranslated

        // 19. Actualizaciones
        { page: "system", anchor: "versions", title: qsTr("Updates & previous versions"), desc: qsTr("View installed versions, see what changed, and roll back"), tags: "actualizaciones actualizar versiones generaciones nixos volver atras rollback anterior cambios updates" }, // untranslated
        { page: "system", anchor: "create", title: qsTr("Tools to create themes and programs"), desc: qsTr("T3 Code, Claude Code, Codex and the programming languages"), tags: "crear programar desarrollo herramientas agentes ia claude codex t3 code bun node rust tema temas developer" }, // untranslated

        // 20. About and Diagnostics
        { page: "about", anchor: "machine", title: qsTr("About this computer"), desc: qsTr("Model, processor, memory, graphics, OS, and computer name"), tags: "acerca de equipo especificaciones procesador cpu ram memoria grafica gpu modelo sistema kernel nombre about" }, // untranslated
        { page: "about", anchor: "diagnostic", title: qsTr("Diagnostics & clean report"), desc: qsTr("Check system services and copy a privacy-safe report"), tags: "diagnostico informe soporte ayuda copiar error sin datos personales fallo diagnostics" } // untranslated
    ];
}

function fold(s) {
    return String(s || "").toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/[^a-z0-9\s.\-]/g, " ").replace(/\s+/g, " ").trim();
}

function tokens(s) {
    var raw = fold(s).split(" ").filter(function(w) { return w.length > 0; });
    var useful = raw.filter(function(w) { return !STOP[w]; });
    return useful.length > 0 ? useful : raw;
}

function query(raw, hw) {
    var q = fold(raw);
    if (!q) return [];
    var toks = tokens(raw);
    var scored = [];
    var list = entries();

    for (var i = 0; i < list.length; i++) {
        var e = list[i];
        if (e.need && hw && hw[e.need] === false) continue;
        var titleF = fold(e.title);
        var descF = fold(e.desc);
        var tagsF = fold(e.tags);
        var has = titleF + " " + descF + " " + tagsF;

        var score = 0;
        if (titleF === q) score += 120;
        else if (titleF.indexOf(q) === 0) score += 90;
        else if (titleF.indexOf(q) >= 0) score += 65;
        else if (tagsF.indexOf(q) >= 0) score += 55;
        else if (descF.indexOf(q) >= 0) score += 40;

        var matched = 0;
        for (var j = 0; j < toks.length; j++) {
            var tk = toks[j];
            if (titleF.indexOf(tk) >= 0) { score += 28; matched++; }
            else if (tagsF.indexOf(tk) >= 0) { score += 20; matched++; }
            else if (descF.indexOf(tk) >= 0) { score += 12; matched++; }
        }
        if (toks.length > 0 && matched === toks.length) score += 30;
        if (score > 0 && (matched >= Math.ceil(toks.length * 0.6) || has.indexOf(q) >= 0)) {
            scored.push({
                page: e.page,
                anchor: e.anchor,
                title: e.title,
                desc: e.desc,
                words: titleF + " " + tagsF,
                score: score
            });
        }
    }

    scored.sort(function(a, b) { return b.score - a.score; });
    return scored.slice(0, 12);
}

// For launcher search: few and confident. Each typed word must start one in the title or its synonyms.
function quick(raw, hw, most) {
    if (fold(raw).length < 3) return [];
    var toks = tokens(raw);
    return query(raw, hw).filter(function(r) {
        var words = r.words.split(" ");
        return toks.every(function(t) { return words.some(function(w) { return w.indexOf(t) === 0; }); });
    }).slice(0, most);
}
