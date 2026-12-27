//! The keys that repeat while held down: volume and brightness. KWin launches a command only once per press, and only tells
//! a program that a key is still down; so this service registers them, and the desktop listens to the topic `held`.
use super::*;
use nakar_settings::shortcuts;

const BUS: &str = "org.kde.kglobalaccel";
/// `SetPresent`: keeps what the person changed in Settings. `IsDefault`: only says which ones it came with.
const PRESENT: u32 = 2;
const DEFAULT: u32 = 8;

fn register(bus: &Connection) -> zbus::Result<()> {
    let accel = Proxy::new(bus, BUS, "/kglobalaccel", "org.kde.KGlobalAccel")?;
    for (action, name, codes) in shortcuts::held() {
        let id = [shortcuts::HELD, &action, "NakarOS", &name];
        // A QKeySequence travels as four keys in a row
        let keys: Vec<(Vec<i32>,)> = codes.iter().map(|c| (vec![*c, 0, 0, 0],)).collect();
        accel.call::<_, _, ()>("doRegister", &(id.as_slice(),))?;
        for flags in [DEFAULT, PRESENT] {
            accel.call_method("setShortcutKeys", &(id.as_slice(), &keys, flags))?;
        }
    }
    Ok(())
}

pub(super) fn start(session: Option<&Connection>, topic: Topic) {
    let Some(bus) = session.cloned() else {
        return;
    };
    let mut count = 0u64;
    let heard = signals(
        &bus,
        "type='signal',interface='org.kde.kglobalaccel.Component',path='/component/nakar_keys'",
        move |m| {
            let again = match m.header().member().map(|n| n.as_str()) {
                Some("globalShortcutPressed") => false,
                Some("globalShortcutRepeated") => true,
                _ => return,
            };
            if let Ok((_, action, _)) = m.body().deserialize::<(String, String, i64)>() {
                count += 1;
                topic.publish(json!({"action": action, "again": again, "count": count}));
            }
        },
    );
    // KWin may start after this service, or start again: whoever answers there is told anew
    let again = bus.clone();
    let renewed = signals(
        &bus,
        "type='signal',interface='org.freedesktop.DBus',member='NameOwnerChanged',arg0='org.kde.kglobalaccel'",
        move |m| {
            if let Ok((_, _, new)) = m.body().deserialize::<(String, String, String)>()
                && !new.is_empty()
            {
                tell(&again);
            }
        },
    );
    if heard.and(renewed).is_ok() {
        tell(&bus);
    }
}

fn tell(bus: &Connection) {
    if let Err(e) = register(bus) {
        eprintln!("The volume and brightness keys: {e}");
    }
}
