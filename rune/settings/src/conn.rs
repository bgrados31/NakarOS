//! Network and Bluetooth.
use crate::{App, forms::Form, parts::*, rows::*, words::{fill, said, say}};
use rune::{El, FileDialogOptions, Tx};
use serde_json::{Value, json};

fn word(v: &Value) -> String { v.as_str().unwrap_or("").to_owned() }

/// A network by its name and password. The password goes to the network service and is not kept here.
fn join(s: &mut App, ssid: &str, hidden: bool) {
    let mut f = Form::new(say(if hidden { "Connect to hidden network" } else { "Connect to Wi‑Fi" }), say("The password is sent directly to the network service and never stored in Settings."), say("Connect"), move |s, _| {
        let Some(f) = &s.form else { return };
        let ssid = f.get(0).trim().to_owned();
        let what = json!({"ssid": ssid, "password": f.get(1), "hidden": hidden});
        s.fill_in("network.wifi_connect", what, fill("Connected to “%1”", &[&ssid]));
    }).entry(say("Network name"), ssid).secret(say("Password (leave blank if open)")).check(say("Show password")).when(|f| !f.get(0).trim().is_empty());
    if hidden { f.entries[0].edit = rune::TextEdit::new(""); }
    s.form = Some(f);
}

/// An address: of DNS servers, of a proxy, of the file that says which proxy.
fn address(s: &mut App, what: &'static str, now: &str) {
    let (title, about, name, done) = match what {
        "dns" => ("DNS servers", "One or more addresses, separated by commas.", "Address (e.g. 1.1.1.1, 9.9.9.9)", "DNS updated"),
        "proxy" => ("Network proxy", "The address of the proxy and its port.", "Address (e.g. 192.168.1.10:8080)", "Manual proxy"),
        _ => ("Automatic proxy", "The address of the file that says which proxy to use.", "Address (e.g. http://example.org/proxy.pac)", "Automatic proxy"),
    };
    s.form = Some(Form::new(say(title), say(about), say("Apply"), move |s, _| {
        let Some(f) = &s.form else { return };
        let is = f.get(0).trim().to_owned();
        let (to, v) = match what {
            "dns" => ("network.dns", json!({"mode": "manual", "servers": is.split([',', ';', ' ']).filter(|x| !x.is_empty()).collect::<Vec<_>>()})),
            "proxy" => ("network.proxy", json!({"mode": "manual", "http": is})),
            _ => ("network.proxy", json!({"mode": "auto", "pacUrl": is})),
        };
        s.fill_in(to, v, say(done));
    }).entry(say(name), now).when(|f| !f.get(0).trim().is_empty()));
}

fn qr(s: &mut App, ssid: String) {
    s.ask_then("network.qr", json!({"ssid": ssid}), move |s, d| {
        let n = d["size"].as_u64().unwrap_or(0) as usize;
        let dots: Vec<bool> = d["modules"].as_array().into_iter().flatten().map(|m| m == true || m.as_i64() == Some(1)).collect();
        if n == 0 || dots.len() != n * n { return s.notice(say("Could not complete action"), true); }
        let about = fill("Scan with your phone camera to join “%1”.", &[&ssid]) + "\n" + &say(if d["security"] == "open" { "Open network (no password)" } else { "Includes this network's saved password" });
        let mut f = Form::new(say("Share Wi‑Fi via QR"), about, say("Close"), |_, _| {});
        f.act = None;
        f.code = Some((n, dots));
        s.form = Some(f);
    });
}

fn import(_: &mut App, tx: &mut Tx) {
    tx.open_file(FileDialogOptions { title: say("Choose VPN config file"), ..Default::default() }, |s: &mut App, got, _| {
        if let Ok(Some(p)) = got { s.now("network.vpn_import", json!({"path": p}), say("VPN added")); }
    });
}

pub fn network(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "network", room };
    let t = &s.theme;
    if p.all().is_null() { return vec![]; }
    let mut all = vec![];

    let plane = p.on("/airplane", false);
    let look = s.area("diagnosis");
    let mut one = vec![
        switch(s, "airplane", &say("Airplane mode"), &say("Turns off all wireless connections at once"), plane, move |s, _| s.now("network.airplane", json!({"enabled": !plane}), say(if plane { "Airplane mode off" } else { "Airplane mode on" }))),
        field(s, &say("Why don't I have internet?"), &look["summary"].as_str().map_or_else(|| say("Checks router, network, and internet access"), str::to_owned)).key("why")
            .child(p.button("check", if s.looking { "Checking…" } else { "Check" }, |s, _| if !s.looking {
                s.looking = true;
                s.ask_then("network.diagnostic", json!({}), |s, d| { s.set_area("diagnosis", d.clone()); });
            })),
    ];
    for (i, x) in look["steps"].as_array().into_iter().flatten().enumerate() {
        let (sign, ink) = match x["status"].as_str() { Some("ok") => ("check", t.accent_text), Some("skip") => ("min", t.muted), _ => ("close", t.danger) };
        one.push(field(s, x["title"].as_str().unwrap_or(""), x["detail"].as_str().unwrap_or("")).key(format!("step-{i}")).child(icon(sign, 16.0, ink)));
    }
    let servers = p.list("/dns/servers").iter().map(word).collect::<Vec<_>>().join(", ");
    let set = p.at("/dns/preset").as_str().unwrap_or("auto").to_owned();
    let mut dns = of(&[("auto", "Automatic (from router)")]);
    for (id, name) in [("cloudflare", "Cloudflare (1.1.1.1)"), ("quad9", "Quad9 (9.9.9.9)"), ("google", "Google (8.8.8.8)")] { dns.push((json!(id), name.into())); } // untranslated
    dns.push((json!("custom"), if set == "custom" && !servers.is_empty() { servers.clone() } else { say("Custom…") }));
    let now = p.text("/proxy/mode");
    let (http, pac) = (p.text("/proxy/http").to_owned(), p.text("/proxy/pacUrl").to_owned());
    let two = vec![
        p.choose_with("/dns", "DNS servers", dns, json!(set), move |s, v| if v == "custom" { address(s, "dns", &servers) } else { s.now("network.dns", json!({"preset": v}), say("DNS updated")) }),
        p.choose_with("/proxy", "Network proxy", of(&[("none", "None"), ("manual", "Manual"), ("auto", "Automatic")]), json!(if now.is_empty() { "none" } else { now }), move |s, v| match v.as_str() {
            Some("manual") => address(s, "proxy", &http),
            Some("auto") => address(s, "pac", &pac),
            _ => s.now("network.proxy", json!({"mode": "none"}), say("Proxy disabled")),
        }),
    ];
    all.push(pair(room, p.sec("airplane", "Connection & diagnostics", one), p.sec("dns", "Network options", two)));

    let vpns = p.list("/vpns");
    let mut three = vec![];
    if vpns.is_empty() { three.push(p.note("No VPN connections", "Import a file to add one")); }
    for v in vpns {
        let (id, on) = (v["id"].clone(), v["active"] == true);
        let key = word(&id);
        let gone = id.clone();
        three.push(field(s, v["name"].as_str().unwrap_or(&key), &say(if on { "Connected" } else { "Disconnected" })).key(format!("vpn-{key}"))
            .child(p.button(format!("vpn-on-{key}"), if on { "Disconnect" } else { "Connect" }, move |s, _| s.now("network.vpn_connect", json!({"id": id, "active": !on}), say(if on { "Disconnected" } else { "Connected" }))))
            .child(p.bin(format!("vpn-bin-{key}"), "Delete", move |s, _| s.now("network.vpn_forget", json!({"id": gone}), said("Removed", "vpn")))));
    }
    let vpn = p.sec_with("vpn", "Private network", "", vec![p.tool("import", "plus", "Import file", import)], three);
    let eth = p.at("/wired");
    if eth["present"] == false { all.push(whole(vpn)); } else {
        let on = eth["connected"] == true;
        let mut four = vec![];
        if on {
            four.push(p.told("Status", eth["speedMbps"].as_u64().filter(|n| *n > 0).map_or_else(|| said("Connected", "device"), |n| fill("%1 Mbps", &[&n.to_string()]))));
            four.extend(p.told_if("IP address", eth["ip4"]["address"].as_str().unwrap_or("")));
            four.extend(p.told_if("Router", eth["ip4"]["gateway"].as_str().unwrap_or("")));
            four.extend(p.told_if("Hardware address", eth["mac"].as_str().unwrap_or("")));
        } else { four.push(p.told("No cable connected", "")); }
        all.push(pair(room, p.sec("cable", "Wired", four), vpn));
    }

    let wifi = p.at("/wifi");
    if wifi["present"] != false {
        let on = wifi["enabled"] == true;
        let ssid = if wifi["connected"] == true { word(&wifi["ssid"]) } else { String::new() };
        let mut five = vec![switch(s, "wifi-on", &say("Wi‑Fi"), &if ssid.is_empty() { say("Nearby Wi‑Fi networks") } else { fill("Connected to “%1”", &[&ssid]) }, on,
            move |s, _| s.now("network.wifi_activate", json!({"enabled": !on}), say(if on { "Wi‑Fi turned off" } else { "Wi‑Fi turned on" })))];
        for n in wifi["networks"].as_array().into_iter().flatten().filter(|_| on) {
            let name = word(&n["ssid"]);
            let (here, saved) = (n["connected"] == true, n["saved"] == true);
            let open = saved || n["security"] == "open";
            let power = n["strength"].as_u64().unwrap_or(0).to_string();
            let mut r = field(s, &if name.is_empty() { say("Hidden network") } else { name.clone() }, &fill(if here { "Connected · %1%" } else { "Signal %1%" }, &[&power])).key(format!("net-{name}"));
            let (a, b, c) = (name.clone(), name.clone(), name.clone());
            if here {
                r = r.child(Button { sign: "grid", ..Button::word(say("QR")) }.go(t, "qr-open", move |s, _| qr(s, a.clone())))
                    .child(p.button("wifi-off", "Disconnect", |s, _| s.now("network.wifi_disconnect", json!({}), say("Wi‑Fi disconnected"))));
            } else {
                r = r.child(p.button(format!("join-{name}"), "Connect", move |s, _| if open { s.now("network.wifi_connect", json!({"ssid": b}), fill("Connected to “%1”", &[&b])) } else { join(s, &b, false) }));
            }
            if saved {
                r = r.child(p.bin(format!("forget-{name}"), "Forget network", move |s, _| {
                    let c = c.clone();
                    s.form = Some(Form::new(fill("Forget “%1”", &[&c]), say("The saved password will be removed."), say("Forget"), move |s, _| s.now("network.wifi_forget", json!({"ssid": c}), say("Network forgotten"))).danger());
                }));
            }
            five.push(r);
        }
        let tools = if on { vec![p.tool("hidden", "plus", "Hidden network", |s, _| join(s, "", true)), p.tool("scan", "refresh", "Scan networks", |s, _| s.now("network.wifi_scan", json!({}), say("Networks refreshed")))] } else { vec![] };
        all.push(whole(p.sec_with("wifi", "Wi‑Fi", ssid, tools, five)));
    }
    all
}

pub fn bluetooth(s: &App, room: f32) -> Vec<El> {
    let p = Page { s, area: "bluetooth", room };
    if p.all().is_null() { return vec![]; }
    if !p.on("/present", true) { return vec![blank(s, "bluetooth", say("Bluetooth unavailable"), say("This computer has no active Bluetooth adapter."), None)]; }
    if !p.on("/powered", false) {
        return vec![blank(s, "bluetooth", say("Bluetooth is off"), say("Turn it on to connect headphones, speakers, or controllers."),
            Some(Button::word(say("Turn on Bluetooth")).filled().size(36.0).go(&s.theme, "bt-on", |s, _| s.now("bluetooth.activate", json!({"enabled": true}), say("Bluetooth turned on")))))];
    }
    let (seen, seeking) = (p.on("/discoverable", false), p.on("/discovering", false));
    let hint = match p.text("/alias") { "" => say("Wireless accessories"), a => fill("Adapter: %1", &[a]) };
    let one = vec![
        switch(s, "bt", &say("Bluetooth"), &hint, true, |s, _| s.now("bluetooth.activate", json!({"enabled": false}), say("Bluetooth turned off"))),
        switch(s, "bt-seen", &say("Discoverable by other devices"), &say("Allows nearby devices to discover this computer"), seen, move |s, _| s.now("bluetooth.visible", json!({"enabled": !seen}), say("Discoverability updated"))),
    ];
    let list = p.list("/devices");
    let mut two = vec![];
    if list.is_empty() { two.push(p.note("No nearby devices", "Click “Search” to find nearby accessories")); }
    for d in list {
        let id = d["id"].clone();
        let key = word(&id);
        let (on, known) = (d["connected"] == true, d["paired"] == true);
        let how = if on { said("Connected", "device") } else { say(if known { "Paired" } else { "Available" }) };
        let hint = d["battery"].as_f64().map_or(how.clone(), |b| fill("%1 · Battery %2%", &[&how, &format!("{b:.0}")]));
        let gone = id.clone();
        let mut r = field(s, d["name"].as_str().or(d["address"].as_str()).unwrap_or(""), &hint).key(format!("bt-{key}"))
            .child(p.button(format!("bt-go-{key}"), if on { "Disconnect" } else { "Connect" }, move |s, _| s.now(if on { "bluetooth.disconnect" } else { "bluetooth.connect" }, json!({"id": id}), if on { said("Disconnected", "bluetooth") } else { say("Connected") })));
        if known { r = r.child(p.bin(format!("bt-bin-{key}"), "Forget", move |s, _| s.now("bluetooth.forget", json!({"id": gone}), say("Device forgotten")))); }
        two.push(r);
    }
    let n = if list.is_empty() { String::new() } else { list.len().to_string() };
    let tools = vec![p.tool("bt-seek", "search", if seeking { "Stop" } else { "Search" }, move |s, _| s.now("bluetooth.search", json!({"enabled": !seeking}), String::new()))];
    vec![pair(room, p.sec("list", "Status", one), p.sec_with("devices", "Devices", n, tools, two))]
}
