//! Before the session ends, the desktop can show something from the theme. It is asked first and given a moment; whether it answers or
//! not, and whatever happens to it, the computer ends up turning off.
use super::{Service, Topic};
use serde_json::{Value as Json, json};
use std::{
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

/// What it has to say that it has seen the request, and the most it can take after that
const ANSWER: Duration = Duration::from_millis(900);
const MOST: Duration = Duration::from_secs(8);

#[derive(Default)]
struct Turn {
    /// The theme in use has something to show
    on: bool,
    seen: bool,
    /// What is being waited for, and which request it is
    waiting: Option<u64>,
    last: u64,
}
#[derive(Default)]
pub(super) struct Curtain {
    pub(super) topic: Topic,
    turn: Mutex<Turn>,
}

#[derive(Debug, PartialEq)]
enum Step {
    /// Not for here
    Pass,
    /// It is already time: it is done now
    Go,
    Done,
    Wait(u64),
}
impl Turn {
    fn step(&mut self, name: &str, a: &Json) -> Step {
        match name {
            "session.curtain" => {
                self.on = a["on"] == true;
                Step::Done
            }
            "session.seen" => {
                self.seen = true;
                Step::Done
            }
            "session.shutdown" | "session.reboot" | "session.logout" => {
                // Asking twice is being in a hurry
                if a["now"] == true || !self.on || self.waiting.is_some() {
                    self.waiting = None;
                    return Step::Go;
                }
                self.last += 1;
                self.seen = false;
                self.waiting = Some(self.last);
                Step::Wait(self.last)
            }
            _ => Step::Pass,
        }
    }
    /// Is this request still waiting? With `seen`, only if nobody has said they saw it.
    fn stuck(&mut self, id: u64, seen: bool) -> bool {
        let yes = self.waiting == Some(id) && !(seen && self.seen);
        if yes {
            self.waiting = None;
        }
        yes
    }
}

impl Service {
    /// `true` if there is nothing else to do for now.
    pub(super) fn curtain(self: Arc<Self>, name: &str, a: &Json) -> bool {
        if !name.starts_with("session.") {
            return false;
        }
        let step = self.curtain.turn.lock().unwrap().step(name, a);
        match step {
            Step::Pass => false,
            Step::Go => {
                self.curtain.topic.publish(json!({"what": ""}));
                false
            }
            Step::Done => true,
            Step::Wait(id) => {
                self.curtain.topic.publish(json!({"what": &name[8..]}));
                let name = name.to_owned();
                thread::spawn(move || {
                    for (time, unseen) in [(ANSWER, true), (MOST, false)] {
                        thread::sleep(time);
                        if self.curtain.turn.lock().unwrap().stuck(id, unseen) {
                            self.curtain.topic.publish(json!({"what": ""}));
                            let _ = self.call(&name, &json!({}));
                            return;
                        }
                    }
                });
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_first_only_if_there_is_something_to_show() {
        let mut t = Turn::default();
        let nothing = json!({});
        assert_eq!(t.step("session.shutdown", &nothing), Step::Go);
        t.step("session.curtain", &json!({"on": true}));
        assert_eq!(t.step("session.lock", &nothing), Step::Pass);
        assert_eq!(t.step("session.shutdown", &nothing), Step::Wait(1));
        // Nobody answers: it goes on, and only once
        assert!(t.stuck(1, true) && !t.stuck(1, false));
    }
    #[test]
    fn ends_when_told_when_hurried_or_when_time_runs_out() {
        let mut t = Turn::default();
        t.step("session.curtain", &json!({"on": true}));
        assert_eq!(t.step("session.reboot", &json!({})), Step::Wait(1));
        t.step("session.seen", &json!({}));
        assert!(!t.stuck(1, true));
        assert_eq!(t.step("session.reboot", &json!({"now": true})), Step::Go);
        assert!(!t.stuck(1, false));
        assert_eq!(t.step("session.reboot", &json!({})), Step::Wait(2));
        assert_eq!(t.step("session.reboot", &json!({})), Step::Go);
        assert_eq!(t.step("session.logout", &json!({})), Step::Wait(3));
        t.step("session.seen", &json!({}));
        assert!(t.stuck(3, false));
    }
}
