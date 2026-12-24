use super::*;

/// Wednesday, December 23, 2026, 14:20
const A: Now = Now {
    year: 2026,
    month: 12,
    day: 23,
    week: 3,
    hour: 14,
    min: 20,
};

fn asks(t: &str) -> V {
    understand(t, &A)
}
/// Days and time of an `at`, counted from today
fn falls(v: &V) -> (i64, String) {
    let today = season(&A, 0, 0, 0);
    (
        (v["when"]["at"].as_i64().unwrap() - today).div_euclid(86_400_000),
        v["when"]["hour"].as_str().unwrap().to_string(),
    )
}

#[test]
fn reminders() {
    for (phrase, text, ms) in [
        (
            "Oye Nako, recuérdame en diez minutos sacar la ropa",
            "Sacar la ropa",
            600_000,
        ),
        (
            "recuérdame sacar la ropa en 10 min",
            "Sacar la ropa",
            600_000,
        ),
        (
            "recuérdame llamar a mamá dentro de una hora y media",
            "Llamar a mamá",
            5_400_000,
        ),
        (
            "recuérdame en 2 horas y 15 minutos que tengo reunión",
            "Tengo reunión",
            8_100_000,
        ),
        (
            "remind me in half an hour to call Ana",
            "Call Ana",
            1_800_000,
        ),
    ] {
        let v = asks(phrase);
        assert_eq!(
            (&v["do"], &v["text"], &v["when"]["inside"]),
            (&json!("reminder"), &json!(text), &json!(ms)),
            "{phrase}: {v}"
        );
    }
    for (phrase, text, days, hour) in [
        (
            "recuérdame mañana a las 8 comprar pan",
            "Comprar pan",
            1,
            "08:00",
        ),
        (
            "recuérdame comprar pan mañana por la mañana",
            "Comprar pan",
            1,
            "09:00",
        ),
        (
            "recuérdame a las siete y media de la noche ver el partido",
            "Ver el partido",
            0,
            "19:30",
        ),
        (
            "recuérdame a las 6 regar las plantas",
            "Regar las plantas",
            0,
            "18:00",
        ),
        ("recuérdame a las 2 dormir", "Dormir", 1, "02:00"),
        (
            "recuérdame el viernes a las 4 pm la entrega",
            "La entrega",
            2,
            "16:00",
        ),
        (
            "recuérdame el 5 de enero a las 10 pagar la renta",
            "Pagar la renta",
            13,
            "10:00",
        ),
        (
            "recuérdame esta noche tomar la pastilla",
            "Tomar la pastilla",
            0,
            "21:00",
        ),
        (
            "recuérdame a las ocho menos cuarto de la mañana salir",
            "Salir",
            1,
            "07:45",
        ),
    ] {
        let v = asks(phrase);
        assert_eq!(
            (&v["do"], v["text"].as_str().unwrap()),
            (&json!("reminder"), text),
            "{phrase}: {v}"
        );
        assert_eq!(falls(&v), (days, hour.to_string()), "{phrase}: {v}");
    }
    assert_eq!(
        asks("recuérdame comprar leche"),
        json!({"do": "missing", "what": "when", "text": "Comprar leche", "to": "reminder"})
    );
    assert_eq!(asks("qué recordatorios tengo")["do"], "time.show");
}

#[test]
fn alarm_list_and_timer_list() {
    let v = asks("pon una alarma a las 7 de la mañana de lunes a viernes");
    assert_eq!(
        (&v["do"], &v["when"]["hour"], &v["when"]["each"]),
        (&json!("alarm"), &json!("07:00"), &json!([1, 2, 3, 4, 5])),
        "{v}"
    );
    let v = asks("despiértame mañana a las 6:30");
    assert_eq!(
        (&v["do"], falls(&v)),
        (&json!("alarm"), (1, "06:30".into())),
        "{v}"
    );
    let v = asks("alarma los lunes y miércoles a las cinco y veinte pm para el gimnasio");
    assert_eq!(
        (&v["when"]["hour"], &v["when"]["each"], &v["name"]),
        (&json!("17:20"), &json!([1, 3]), &json!("El gimnasio")),
        "{v}"
    );
    for (f, ms, name) in [
        (
            "pon un temporizador de 5 minutos para la pasta",
            300_000,
            "La pasta",
        ),
        ("temporizador treinta y cinco segundos", 35_000, ""),
        ("avísame en 20 minutos", 1_200_000, ""),
        ("timer 90s", 90_000, ""),
    ] {
        let v = asks(f);
        assert_eq!(v, json!({"do": "timer", "ms": ms, "name": name}), "{f}");
    }
    assert_eq!(asks("pon una alarma")["do"], "missing");
    assert_eq!(
        asks("quita todas las alarmas"),
        json!({"do": "time.remove", "what": "alarmList"})
    );
}

#[test]
fn the_machine() {
    for (f, v) in [
        ("sube el volumen", json!({"do": "volume", "more": 10})),
        ("pon el volumen al 40", json!({"do": "volume", "a": 40})),
        (
            "volumen al cuarenta y cinco por ciento",
            json!({"do": "volume", "a": 45}),
        ),
        ("baja el brillo", json!({"do": "brightness", "more": -10})),
        ("brillo al máximo", json!({"do": "brightness", "a": 100})),
        ("silencio total", json!({"do": "silence", "on": true})),
        ("activa el modo oscuro", json!({"do": "mode", "a": "dark"})),
        ("quita el modo oscuro", json!({"do": "mode", "a": "light"})),
        ("dark mode", json!({"do": "mode", "a": "dark"})),
        ("apaga el wifi", json!({"do": "wifi", "on": false})),
        (
            "enciende el bluetooth",
            json!({"do": "bluetooth", "on": true}),
        ),
        (
            "activa no molestar",
            json!({"do": "notices.hush", "on": true, "ms": 0}),
        ),
        (
            "quita el no molestar",
            json!({"do": "notices.hush", "on": false, "ms": 0}),
        ),
        (
            "haz una captura de la ventana",
            json!({"do": "capture", "what": "window"}),
        ),
        (
            "graba la pantalla",
            json!({"do": "capture", "what": "record"}),
        ),
        ("cuánta batería queda", json!({"do": "battery"})),
        (
            "apaga el computador",
            json!({"do": "session", "what": "shutdown"}),
        ),
        (
            "bloquea el equipo",
            json!({"do": "session", "what": "lock"}),
        ),
        ("siguiente canción", json!({"do": "music", "what": "next"})),
        ("pausa la música", json!({"do": "music", "what": "pause"})),
        ("qué está sonando", json!({"do": "music.show"})),
        (
            "cierra esta ventana",
            json!({"do": "window", "what": "close"}),
        ),
        (
            "pon la ventana a la izquierda",
            json!({"do": "window", "what": "left"}),
        ),
        ("minimiza todo", json!({"do": "window", "what": "desktop"})),
        ("qué hora es", json!({"do": "hour"})),
        ("para", json!({"do": "stop"})),
    ] {
        assert_eq!(asks(f), v, "{f}");
    }
}

#[test]
fn open_search_and_jot() {
    for (f, v) in [
        (
            "Nako, ¿puedes abrir la galería, por favor?",
            json!({"do": "app.open", "what": "galería"}),
        ),
        (
            "abre Visual Studio Code",
            json!({"do": "app.open", "what": "Visual Studio Code"}),
        ),
        (
            "abre ajustes de sonido",
            json!({"do": "settings", "at": "sonido"}),
        ),
        (
            "cierra Firefox",
            json!({"do": "app.close", "what": "Firefox"}),
        ),
        (
            "busca el contrato",
            json!({"do": "search", "what": "contrato"}),
        ),
        (
            "busca recetas de arepas en internet",
            json!({"do": "web", "what": "recetas de arepas"}),
        ),
        (
            "anota que hay que comprar café",
            json!({"do": "note", "text": "hay que comprar café"}),
        ),
        (
            "abre el portapapeles",
            json!({"do": "panel", "what": "clipboard"}),
        ),
    ] {
        assert_eq!(asks(f), v, "{f}");
    }
}

#[test]
fn sums_and_games() {
    assert_eq!(asks("cuánto es 15 por 8")["copy"], "120");
    assert_eq!(asks("cuánto es el 15 por ciento de 80")["copy"], "12");
    assert_eq!(asks("cuánto es siete mas cinco")["copy"], "12");
    assert_eq!(asks("2+2")["copy"], "4");
    for (f, q) in [
        ("baila", "dance"),
        ("haz una ola", "wave"),
        ("Nako, surfea", "wave"),
        ("ola", "hello"),
        ("pesca algo", "fish"),
        ("vamos a la playa", "beach"),
        ("haz un castillo", "castle"),
        ("cuéntame un chiste", "joke"),
        ("Hola Nako", "hello"),
        ("muchas gracias", "thanks"),
        ("lanza una moneda", "coin"),
        ("qué puedes hacer", "help"),
        ("vete", "hide"),
    ] {
        assert_eq!(asks(f)["what"], q, "{f}: {}", asks(f));
    }
    assert_eq!(
        asks("ponte el gorro de navidad"),
        json!({"do": "nako", "what": "wear", "thing": "christmas_hat"})
    );
    assert_eq!(asks("nako")["do"], "call");
    assert_eq!(
        asks("explícame la teoría de la relatividad con un ejemplo")["do"],
        "nothing"
    );
    assert_eq!(asks("  ")["do"], "nothing");
}

#[test]
fn memories() {
    let saves = |t: &str| json!({"do": "memory.save", "text": t});
    let searches = |t: &str| json!({"do": "memory.search", "text": t});
    for (f, v) in [
        (
            "recuerda que el pasaporte está en el cajón azul",
            saves("El pasaporte está en el cajón azul"),
        ),
        (
            "Nako, recuerda: la talla de mamá es la 38",
            saves("La talla de mamá es la 38"),
        ),
        (
            "acuérdate de que a Ana le gustan los tulipanes",
            saves("A Ana le gustan los tulipanes"),
        ),
        (
            "recuerda que el cumpleaños de Ana es el 5 de mayo",
            saves("El cumpleaños de Ana es el 5 de mayo"),
        ),
        ("¿dónde está mi pasaporte?", searches("pasaporte")),
        ("dónde dejé las llaves", searches("llaves")),
        ("qué sabes de Ana", searches("Ana")),
        (
            "qué día es el cumpleaños de Ana",
            searches("cumpleaños de Ana"),
        ),
        ("qué recuerdas", json!({"do": "memory.show"})),
        (
            "olvida lo del pasaporte",
            json!({"do": "memory.remove", "text": "pasaporte"}),
        ),
        (
            "cuál es la talla de mamá",
            json!({"do": "memory.search", "text": "talla de mamá", "doubt": true}),
        ),
    ] {
        assert_eq!(asks(f), v, "{f}");
    }
    // Anything with a time, or to be done, stays a reminder
    for f in [
        "recuerda que mañana a las 5 es la reunión",
        "recuerda comprar pan mañana",
        "recuerda que tengo que llamar a Luis en 10 minutos",
    ] {
        assert_eq!(asks(f)["do"], "reminder", "{f}: {}", asks(f));
    }
    assert_eq!(asks("recuerda comprar pan")["do"], "missing");
    assert_eq!(asks("qué día es hoy")["do"], "date");
    assert_eq!(asks("qué día es")["do"], "date");
}

#[test]
fn company() {
    let focus = |ms: u64| json!({"do": "focus", "on": true, "ms": ms});
    let letter = |p: &str, t: &str| json!({"do": "bottle.write", "to": p, "text": t});
    for (f, v) in [
        ("quiero estudiar 25 minutos", focus(1_500_000)),
        ("voy a estudiar", focus(0)),
        ("modo concentración una hora", focus(3_600_000)),
        ("pon un pomodoro", focus(0)),
        ("voy a trabajar 50 minutos", focus(3_000_000)),
        (
            "ya terminé de estudiar",
            json!({"do": "focus", "on": false}),
        ),
        ("cuánto queda", json!({"do": "focus.show"})),
        ("cuánto he estudiado hoy", json!({"do": "focus.today"})),
        (
            "un descanso de 10 minutos",
            json!({"do": "focus.pause", "ms": 600_000}),
        ),
        ("escribe una carta para Lucía", letter("Lucía", "")),
        (
            "manda un mensaje en una botella a mi yo del futuro",
            letter("me", ""),
        ),
        ("escríbele a Ana", letter("Ana", "")),
        ("escribe una carta", letter("", "")),
        (
            "dile a Lucía que ya compré el pan",
            letter("Lucía", "Ya compré el pan"),
        ),
        ("tengo cartas", json!({"do": "bottle.show"})),
        ("lee la botella", json!({"do": "bottle.show"})),
        (
            "ordena mis descargas",
            json!({"do": "downloads", "what": "sort"}),
        ),
        (
            "deja las descargas como estaban",
            json!({"do": "downloads", "what": "undo"}),
        ),
        (
            "deshaz lo de descargas",
            json!({"do": "downloads", "what": "undo"}),
        ),
        ("qué me perdí", json!({"do": "summary"})),
        (
            "enséñame tu colección",
            json!({"do": "nook", "tab": "showcase"}),
        ),
        ("abre tu casita", json!({"do": "nook", "tab": "beach"})),
        (
            "qué copié antes",
            json!({"do": "panel", "what": "clipboard"}),
        ),
    ] {
        assert_eq!(asks(f), v, "{f}");
    }
    // Existing behavior keeps meaning the same thing
    for (f, d) in [
        ("recuérdame estudiar mañana a las 5", "reminder"),
        ("abre descargas", "app.open"),
        ("escribe que hay que comprar café", "note"),
        ("anota escribir una carta a mamá", "note"),
        ("dile hola", "nako"),
        ("busca la carta del banco", "search"),
        ("a la playa", "nako"),
        ("pausa", "music"),
        ("cuánto falta para navidad", "calculate"),
    ] {
        assert_eq!(asks(f)["do"], d, "{f}: {}", asks(f));
    }
}
