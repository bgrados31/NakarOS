//! What has been changed and waits for "Save changes". The pages do not know about it: they are given the state of the computer with the changes on top.
use serde_json::{Map, Value};

pub struct Draft {
    pub area: &'static str,
    /// Where it is in the state of its area: "/mouse/speed". About one thing of a list, "/apps", and `of` says which.
    at: String,
    of: Option<(&'static str, String, &'static str)>,
    pub v: Value,
    /// What is sent when it is about one thing of a list.
    alone: Option<Value>,
}

/// 1 and 1.0 are the same.
pub fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) { (Some(a), Some(b)) => (a - b).abs() < 1e-6, _ => a == b }
}
fn put(state: &mut Value, at: &str, v: Value) {
    let mut now = state;
    for k in at.split('/').skip(1) {
        if !now.is_object() { *now = Value::Object(Map::new()); }
        now = &mut now[k];
    }
    *now = v;
}
fn one<'a>(state: &'a Value, d: &Draft) -> &'a Value {
    let there = state.pointer(&d.at).unwrap_or(&Value::Null);
    match &d.of {
        None => there,
        Some((id, is, what)) => there.as_array().and_then(|l| l.iter().find(|x| x[*id] == is.as_str())).map_or(&Value::Null, |x| &x[*what]),
    }
}

#[derive(Default)]
pub struct Drafts(Vec<Draft>);
impl Drafts {
    /// Putting something back the way it was is not a change.
    fn add(&mut self, real: &Value, d: Draft) {
        self.0.retain(|x| !(x.area == d.area && x.at == d.at && x.of == d.of));
        if !same(one(real, &d), &d.v) { self.0.push(d); }
    }
    pub fn set(&mut self, real: &Value, area: &'static str, at: &str, v: Value) {
        self.add(real, Draft { area, at: at.into(), of: None, v, alone: None });
    }
    pub fn set_one(&mut self, real: &Value, area: &'static str, list: &str, of: (&'static str, String, &'static str), v: Value, alone: Value) {
        self.add(real, Draft { area, at: list.into(), of: Some(of), v, alone: Some(alone) });
    }
    /// The same changes on a state that has moved meanwhile.
    pub fn settle(&mut self, area: &str, real: &Value) { self.0.retain(|d| d.area != area || !same(one(real, d), &d.v)); }
    pub fn shown(&self, area: &str, real: &Value) -> Value {
        let mut out = real.clone();
        for d in self.0.iter().filter(|d| d.area == area) {
            match &d.of {
                None => put(&mut out, &d.at, d.v.clone()),
                Some((id, is, what)) => for x in out.pointer_mut(&d.at).and_then(Value::as_array_mut).into_iter().flatten() {
                    if x[*id] == is.as_str() { x[*what] = d.v.clone(); }
                },
            }
        }
        out
    }
    pub fn count(&self, of: impl Fn(&str) -> bool) -> usize { {
        // A layout and its variant are one change
        let twin = |d: &Draft| d.at == "/keyboard/variants" && self.0.iter().any(|o| o.at == "/keyboard/layouts");
        self.0.iter().filter(|d| of(d.area) && !twin(d)).count()
    } }
    pub fn areas(&self) -> Vec<&'static str> {
        let mut all: Vec<_> = self.0.iter().map(|d| d.area).collect();
        all.dedup();
        all.sort();
        all.dedup();
        all
    }
    pub fn forget(&mut self, area: &str) { self.0.retain(|d| d.area != area); }
    /// Saved: what has been changed again meanwhile stays.
    pub fn saved(&mut self, area: &str, was: &[Value]) {
        let mut i = 0;
        self.0.retain(|d| { if d.area != area { return true; } i += 1; was.get(i - 1).is_none_or(|w| !same(w, &d.v)) });
    }
    pub fn values(&self, area: &str) -> Vec<Value> { self.0.iter().filter(|d| d.area == area).map(|d| d.v.clone()).collect() }

    /// What is sent to save an area, and what would undo it. `strip`: how much of the place is not part of the order.
    pub fn orders(&self, area: &str, real: &Value) -> (Vec<Value>, Vec<Value>) {
        let (mut now, mut was) = (Value::Null, Value::Null);
        let (mut go, mut back) = (vec![], vec![]);
        for d in self.0.iter().filter(|d| d.area == area) {
            let old = one(real, d);
            if let (Some(a), Some((_, _, what))) = (&d.alone, &d.of) {
                let mut b = a.clone();
                for x in b.as_object_mut().into_iter().flat_map(|o| o.values_mut()) { x[*what] = old.clone(); }
                go.push(a.clone());
                if !old.is_null() { back.push(b); }
                continue;
            }
            // Two areas are sent with another shape than the one they are read with
            let at = match (area, d.at.as_str()) { ("appearance", "/mode/mode") => "/mode", ("screens", at) => at.strip_prefix("/nightlight").unwrap_or(at), (_, at) => at };
            put(&mut now, at, d.v.clone());
            if !old.is_null() { put(&mut was, at, old.clone()); }
        }
        if !now.is_null() { go.insert(0, now); }
        if !was.is_null() { back.insert(0, was); }
        (go, back)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn back_as_it_was_is_no_change() {
        let real = json!({"mouse": {"speed": 0, "flat": false}});
        let mut d = Drafts::default();
        d.set(&real, "input", "/mouse/speed", json!(0.5));
        d.set(&real, "input", "/mouse/flat", json!(true));
        assert_eq!(d.count(|_| true), 2);
        assert_eq!(d.shown("input", &real), json!({"mouse": {"speed": 0.5, "flat": true}}));
        d.set(&real, "input", "/mouse/speed", json!(0.0));
        assert_eq!(d.orders("input", &real), (vec![json!({"mouse": {"flat": true}})], vec![json!({"mouse": {"flat": false}})]));
        d.settle("input", &json!({"mouse": {"flat": true}}));
        assert_eq!(d.count(|_| true), 0);
    }
    #[test]
    fn one_of_a_list_goes_alone() {
        let real = json!({"apps": [{"id": "a", "enabled": true}, {"id": "b", "enabled": true}]});
        let mut d = Drafts::default();
        d.set_one(&real, "notifications", "/apps", ("id", "b".into(), "enabled"), json!(false), json!({"app": {"id": "b", "enabled": false}}));
        assert_eq!(d.shown("notifications", &real)["apps"][1]["enabled"], false);
        assert_eq!(d.shown("notifications", &real)["apps"][0]["enabled"], true);
        assert_eq!(d.orders("notifications", &real), (vec![json!({"app": {"id": "b", "enabled": false}})], vec![json!({"app": {"id": "b", "enabled": true}})]));
    }
    #[test]
    fn other_shapes() {
        let mut d = Drafts::default();
        d.set(&json!({"mode": {"mode": "light", "now": "light"}}), "appearance", "/mode/mode", json!("dark"));
        assert_eq!(d.orders("appearance", &json!({"mode": {"mode": "light"}})).0, [json!({"mode": "dark"})]);
        d.set(&json!({}), "screens", "/nightlight/on", json!(true));
        assert_eq!(d.orders("screens", &json!({})), (vec![json!({"on": true})], vec![]));
    }
    #[test]
    fn changed_again_while_saving() {
        let mut d = Drafts::default();
        d.set(&json!({}), "power", "/lockMin", json!(5));
        let sent = d.values("power");
        d.set(&json!({}), "power", "/lockMin", json!(10));
        d.saved("power", &sent);
        assert_eq!(d.count(|_| true), 1);
    }
}
