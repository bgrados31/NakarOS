//! Which graphics card KWin draws with, asked to KWin itself. Guessing it is dangerous: with a driver that is not the one of
//! that card, a window ends up drawn by the processor.
use rustix::fs::{major, minor};
use std::{fs, path::Path};
use wayland_client::{
    Connection, Dispatch, QueueHandle,
    globals::{GlobalListContents, registry_queue_init},
    protocol::wl_registry,
};
use wayland_protocols::wp::linux_dmabuf::zv1::client::{
    zwp_linux_dmabuf_feedback_v1::{self as answer, ZwpLinuxDmabufFeedbackV1 as Answer},
    zwp_linux_dmabuf_v1::{self as buffers, ZwpLinuxDmabufV1 as Buffers},
};

const NVIDIA: &str = "0x10de";

/// There is an NVIDIA card, but the screen is drawn by another one.
pub fn spare_nvidia() -> bool {
    let sys = Path::new("/sys");
    has_nvidia(sys) && main_card().is_some_and(|card| is_other(sys, card))
}

fn vendor(device: &Path) -> Option<String> {
    let text = fs::read_to_string(device.join("device/vendor")).ok()?;
    Some(text.trim().to_string())
}

fn has_nvidia(sys: &Path) -> bool {
    let cards = fs::read_dir(sys.join("class/drm"));
    cards.is_ok_and(|all| {
        all.flatten()
            .any(|c| vendor(&c.path()).as_deref() == Some(NVIDIA))
    })
}

/// A known card that is not NVIDIA's. If it can't be known, no.
fn is_other(sys: &Path, card: u64) -> bool {
    let device = sys.join(format!("dev/char/{}:{}", major(card), minor(card)));
    vendor(&device).is_some_and(|v| v != NVIDIA)
}

#[derive(Default)]
struct Asks {
    card: Option<u64>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Asks {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl Dispatch<Buffers, ()> for Asks {
    fn event(
        _: &mut Self,
        _: &Buffers,
        _: buffers::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl Dispatch<Answer, ()> for Asks {
    fn event(
        asks: &mut Self,
        _: &Answer,
        event: answer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let answer::Event::MainDevice { device } = event {
            asks.card = device.try_into().ok().map(u64::from_ne_bytes);
        }
    }
}

fn main_card() -> Option<u64> {
    let connection = Connection::connect_to_env().ok()?;
    let (globals, mut queue) = registry_queue_init::<Asks>(&connection).ok()?;
    // From version 6 on, this event is no longer sent
    let buffers: Buffers = globals.bind(&queue.handle(), 4..=5, ()).ok()?;
    buffers.get_default_feedback(&queue.handle(), ());
    let mut asks = Asks::default();
    queue.roundtrip(&mut asks).ok()?;
    asks.card
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::fs::makedev;

    #[test]
    fn only_another_known_card_leaves_nvidia_aside() {
        let sys = std::env::temp_dir().join(format!("nakar-card-{}", std::process::id()));
        let place = |path: &str, vendor: &str| {
            let device = sys.join(path).join("device");
            fs::create_dir_all(&device).unwrap();
            fs::write(device.join("vendor"), format!("{vendor}\n")).unwrap();
        };
        assert!(!has_nvidia(&sys));
        place("class/drm/card1", "0x8086");
        assert!(!has_nvidia(&sys));
        place("class/drm/card0", NVIDIA);
        assert!(has_nvidia(&sys));
        place("dev/char/226:128", "0x8086");
        place("dev/char/226:129", NVIDIA);
        assert!(is_other(&sys, makedev(226, 128)));
        assert!(!is_other(&sys, makedev(226, 129)));
        assert!(!is_other(&sys, makedev(226, 130)));
        fs::remove_dir_all(&sys).unwrap();
    }
}
