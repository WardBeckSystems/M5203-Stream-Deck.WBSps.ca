// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! STREAM DECK (the XTM's CONTROL → STREAM DECK rack; user, 2026-12-12: "under control, I would like a new rack called
//! STREAM DECK", "a panel that is page 1 … made up of modes 2 buttons wide … 4 tall a little screen and a knob", "make
//! one of each and then make an editor … a bunch of pages with a scroll wheel like the presets in the logic", "there
//! will need to be a PUSH TO STREAM DECK").
//!
//! A page is the Stream Deck + XL's face: 9 columns × 4 rows of keys (36, row by row) and 6 knobs, each knob with its
//! piece of the screen above it. The XTM lays a page out as four modules two keys wide and one a key wide (9 columns),
//! the knobs under them. Every key and knob is bound to one of the Tap's parameters (wbs_plugin::params: the same list
//! IS-07, IS-12, LOGIC and the API card read), so a key does what that control does wherever it shows:
//!
//!   key   bool: LATCH (each press flips it) or MOMENTARY (on while held); action: fires; enum / text: sets `value`
//!   knob  number: each detent moves it by its step × `scale`; pushed: back to `home` when it has one
//!
//! Lit = the parameter is on (a bool true, an enum at the key's value). Kept in streamdeck.json beside the log.
//!
//! GET  /api/streamdeck   {page, pages: [{name, keys: [36 × key|null], knobs: [6 × knob|null]}], device}
//! POST /api/streamdeck   {"page": 2}                         the page shown (here and on the device)
//!                        {"press": {"key": 0, "down": true}}  a key pressed or let go (the face; the device the same)
//!                        {"turn": {"knob": 0, "by": 1}}       a knob turned (detents), {"turn": {"knob": 0, "push": true}}
//!                        {"pages": [...]}                     the editor's pages, all of them
//!                        {"push": true}                       PUSH TO STREAM DECK: find the device and drive it

#[cfg(feature = "device")]
mod deck;
pub mod font;
mod plugin;
pub use plugin::plug;

use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// The Stream Deck + XL: 9 × 4 keys, 6 knobs.
pub const COLS: usize = 9;
pub const ROWS: usize = 4;
pub const KEYS: usize = COLS * ROWS;
pub const KNOBS: usize = 6;
/// Most pages kept.
pub const MAX_PAGES: usize = 64;

pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

struct State {
    page: usize,
    pages: Vec<Value>,
    /// the device: found, kind, serial, error (the face's PUSH lamp)
    device: Value,
    /// bumped on every change the device must draw again
    rev: u64,
}

fn st() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(State { page: 0, pages: default_pages(), device: json!({"found": false, "pushed": false, "kind": "", "serial": "", "error": ""}), rev: 0 }))
}

fn key(label: &str, path: &str, mode: &str) -> Value {
    json!({"label": label, "path": path, "mode": mode})
}
fn knob(label: &str, path: &str) -> Value {
    json!({"label": label, "path": path, "scale": 1.0})
}
/// A key's place on the page: column c (0 … 8), row r (0 … 3).
fn at(c: usize, r: usize) -> usize {
    r * COLS + c
}

/// One of each (user: "make one of each"): INTERCOM, CONSOLE, and a blank page to fill.
pub fn default_pages() -> Vec<Value> {
    // INTERCOM: the eight announcer turrets two to a module (MIC ON latched, TALKBACK held), the knobs their speakers;
    // the M451 talkback in the narrow module, its level and threshold on knobs 5 and 6
    let mut keys = vec![Value::Null; KEYS];
    for s in 1..=8usize {
        let c = s - 1;
        keys[at(c, 0)] = key(&format!("MIC {s}"), &format!("coms/stn/{s}/mic"), "latch");
        keys[at(c, 1)] = key(&format!("TB {s}"), &format!("coms/stn/{s}/talkback"), "momentary");
    }
    keys[at(8, 0)] = key("OP TALK", "coms/talkback/op", "momentary");
    keys[at(8, 1)] = key("PROD TALK", "coms/talkback/prod", "momentary");
    keys[at(8, 2)] = key("SLATE", "coms/talkback/slate", "momentary");
    keys[at(8, 3)] = key("ALL OFF", "coms/talkback/all/off", "action");
    let mut knobs = vec![Value::Null; KNOBS];
    for k in 0..4usize {
        knobs[k] = knob(&format!("SPK {}", 2 * k + 1), &format!("coms/stn/{}/speaker", 2 * k + 1));
    }
    knobs[4] = knob("TB LEVEL", "coms/talkback/level");
    knobs[5] = knob("TB THRESH", "coms/talkback/threshold");
    let intercom = json!({"name": "INTERCOM", "keys": keys, "knobs": knobs});

    // CONSOLE: faders 1 … 8, a column each (CH ON, SOLO, MASTER 1, MASTER 2), the knobs their levels; the narrow module
    // the monitor (MUTE, DIM, MONO, FOLLOW), its level and ceiling on knobs 5 and 6
    let mut keys = vec![Value::Null; KEYS];
    for f in 1..=8usize {
        let c = f - 1;
        keys[at(c, 0)] = key(&format!("ON {f}"), &format!("faders/{f}/on"), "latch");
        keys[at(c, 1)] = key(&format!("SOLO {f}"), &format!("faders/{f}/solo"), "latch");
        keys[at(c, 2)] = key(&format!("M1 {f}"), &format!("faders/{f}/m1"), "latch");
        keys[at(c, 3)] = key(&format!("M2 {f}"), &format!("faders/{f}/m2"), "latch");
    }
    keys[at(8, 0)] = key("MUTE", "headphones/mute", "latch");
    keys[at(8, 1)] = key("DIM", "headphones/dim", "latch");
    keys[at(8, 2)] = key("MONO", "headphones/mono", "latch");
    keys[at(8, 3)] = key("FOLLOW", "headphones/follow", "latch");
    let mut knobs = vec![Value::Null; KNOBS];
    for k in 0..4usize {
        knobs[k] = knob(&format!("FADER {}", 2 * k + 1), &format!("faders/{}/level", 2 * k + 1));
    }
    knobs[4] = knob("HP LEVEL", "headphones/level");
    knobs[5] = knob("HP CEILING", "headphones/ceiling");
    let console = json!({"name": "CONSOLE", "keys": keys, "knobs": knobs});

    let blank = json!({"name": "PAGE 3", "keys": vec![Value::Null; KEYS], "knobs": vec![Value::Null; KNOBS]});
    vec![intercom, console, blank]
}

/// A page made whole: a name, exactly 36 keys and 6 knobs (each an object with a path, or null).
fn clean_page(p: &Value, n: usize) -> Value {
    let name = p["name"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(|s| s.chars().take(16).collect::<String>()).unwrap_or_else(|| format!("PAGE {}", n + 1));
    let one = |v: &Value, knob: bool| -> Value {
        let Some(path) = v["path"].as_str().filter(|s| !s.is_empty()) else { return Value::Null };
        let label: String = v["label"].as_str().unwrap_or("").chars().take(12).collect();
        let mut o = Map::new();
        o.insert("label".into(), json!(label));
        o.insert("path".into(), json!(path));
        if knob {
            o.insert("scale".into(), json!(v["scale"].as_f64().filter(|x| *x > 0.0).unwrap_or(1.0)));
            if let Some(h) = v["home"].as_f64() {
                o.insert("home".into(), json!(h));
            }
        } else {
            let mode = v["mode"].as_str().filter(|m| matches!(*m, "latch" | "momentary" | "action" | "set")).unwrap_or("latch");
            o.insert("mode".into(), json!(mode));
            if !v["value"].is_null() {
                o.insert("value".into(), v["value"].clone());
            }
        }
        Value::Object(o)
    };
    let list = |a: &Value, len: usize, knob: bool| -> Vec<Value> { (0..len).map(|i| one(&a[i], knob)).collect() };
    json!({"name": name, "keys": list(&p["keys"], KEYS, false), "knobs": list(&p["knobs"], KNOBS, true)})
}

/// What a key or knob shows now: its parameter's value, and whether a key is lit.
fn shown(k: &Value) -> (Value, bool) {
    let Some(path) = k["path"].as_str() else { return (Value::Null, false) };
    let v = wbs_plugin::params::value(path);
    let lit = match (&v, &k["value"]) {
        (Value::Bool(b), _) => *b,
        (x, want) if !want.is_null() => x == want,
        _ => false,
    };
    (v, lit)
}

/// The page shown with its keys' and knobs' values (the face and the device draw from this).
pub fn page_now() -> Value {
    let (page, p) = { let g = lock(st()); (g.page, g.pages.get(g.page).cloned().unwrap_or(Value::Null)) };
    let keys: Vec<Value> = (0..KEYS).map(|i| { let (v, lit) = shown(&p["keys"][i]); json!({"value": v, "lit": lit}) }).collect();
    let knobs: Vec<Value> = (0..KNOBS).map(|i| json!({"value": shown(&p["knobs"][i]).0})).collect();
    json!({"page": page, "keys": keys, "knobs": knobs})
}

pub fn status() -> Value {
    let g = lock(st());
    json!({"page": g.page, "pages": g.pages, "device": g.device, "cols": COLS, "rows": ROWS, "knobs": KNOBS, "rev": g.rev,
           "device_driver": cfg!(feature = "device")})
}

/// The values the face polls (cheap: only the page shown).
pub fn values() -> Value {
    wbs_plugin::params::want(); // someone looks: the registry reads at its quick rate
    page_now()
}

fn param(path: &str) -> Option<wbs_plugin::params::Param> {
    wbs_plugin::params::find(path).map(|e| e.param)
}

/// A key pressed (down) or let go: what it is bound to happens.
pub fn press(i: usize, down: bool) -> Result<(), String> {
    let k = { let g = lock(st()); g.pages.get(g.page).map(|p| p["keys"][i].clone()).unwrap_or(Value::Null) };
    let Some(path) = k["path"].as_str() else { return Ok(()) };
    let p = param(path).ok_or_else(|| format!("no parameter {path}"))?;
    use wbs_plugin::params::Kind;
    let mode = k["mode"].as_str().unwrap_or("latch");
    let r = match (&p.kind, mode) {
        (Kind::Action, _) if down => wbs_plugin::params::set(path, &Value::Null).map(|_| ()),
        (Kind::Bool, "momentary") => wbs_plugin::params::set(path, &json!(down)).map(|_| ()),
        (Kind::Bool, _) if down => {
            let now = wbs_plugin::params::value(path).as_bool().unwrap_or(false);
            wbs_plugin::params::set(path, &json!(!now)).map(|_| ())
        }
        (_, _) if down && !k["value"].is_null() => wbs_plugin::params::set(path, &k["value"]).map(|_| ()),
        _ => Ok(()),
    };
    bump();
    r
}

/// A knob turned `by` detents (its step × scale each), or pushed (back to its home).
pub fn turn(i: usize, by: f64, push: bool) -> Result<(), String> {
    let k = { let g = lock(st()); g.pages.get(g.page).map(|p| p["knobs"][i].clone()).unwrap_or(Value::Null) };
    let Some(path) = k["path"].as_str() else { return Ok(()) };
    let p = param(path).ok_or_else(|| format!("no parameter {path}"))?;
    let wbs_plugin::params::Kind::Number { min, max, step, .. } = p.kind else { return Err(format!("{path} is not a number")) };
    let to = if push {
        match k["home"].as_f64() { Some(h) => h, None => return Ok(()) }
    } else {
        let now = wbs_plugin::params::value(path).as_f64().unwrap_or(min);
        let step = if step > 0.0 { step } else { (max - min) / 100.0 };
        (now + by * step * k["scale"].as_f64().unwrap_or(1.0)).clamp(min, max)
    };
    let r = wbs_plugin::params::set(path, &json!(to)).map(|_| ());
    bump();
    r
}

pub(crate) fn bump() {
    lock(st()).rev += 1;
}

#[cfg_attr(not(feature = "device"), allow(dead_code))]
pub(crate) fn rev() -> u64 {
    lock(st()).rev
}

pub(crate) fn set_device(d: Value) {
    let mut g = lock(st());
    g.device = d;
    g.rev += 1;
}

/// The page shown, moved (wraps round).
pub fn go(page: i64) {
    let mut g = lock(st());
    let n = g.pages.len().max(1) as i64;
    g.page = page.rem_euclid(n) as usize;
    g.rev += 1;
}

/// The page shown, its name and its 36 keys / 6 knobs (the device draws them).
#[cfg_attr(not(feature = "device"), allow(dead_code))]
pub(crate) fn current() -> Value {
    let g = lock(st());
    g.pages.get(g.page).cloned().unwrap_or(Value::Null)
}

/// Apply one POST; the reply is the rack.
pub fn post(d: &Map<String, Value>) -> Result<Value, String> {
    if let Some(a) = d.get("pages").and_then(Value::as_array) {
        if a.is_empty() {
            return Err("pages: at least one".into());
        }
        let pages: Vec<Value> = a.iter().take(MAX_PAGES).enumerate().map(|(n, p)| clean_page(p, n)).collect();
        let mut g = lock(st());
        g.page = g.page.min(pages.len() - 1);
        g.pages = pages;
        g.rev += 1;
        drop(g);
        save();
    }
    if let Some(p) = d.get("page").and_then(Value::as_i64) {
        go(p);
        save();
    }
    if let Some(p) = d.get("press") {
        let i = p["key"].as_u64().filter(|i| (*i as usize) < KEYS).ok_or("press.key: 0 … 35")? as usize;
        press(i, p["down"].as_bool().unwrap_or(true))?;
    }
    if let Some(t) = d.get("turn") {
        let i = t["knob"].as_u64().filter(|i| (*i as usize) < KNOBS).ok_or("turn.knob: 0 … 5")? as usize;
        turn(i, t["by"].as_f64().unwrap_or(0.0), t["push"].as_bool().unwrap_or(false))?;
    }
    if d.get("reset").and_then(Value::as_bool) == Some(true) {
        let mut g = lock(st());
        g.pages = default_pages();
        g.page = 0;
        g.rev += 1;
        drop(g);
        save();
    }
    if d.get("push").and_then(Value::as_bool) == Some(true) {
        push();
    }
    Ok(status())
}

/// PUSH TO STREAM DECK: find the device and drive it with the pages (no driver in this build: say so).
fn push() {
    #[cfg(feature = "device")]
    deck::push();
    #[cfg(not(feature = "device"))]
    set_device(json!({"found": false, "pushed": false, "kind": "", "serial": "",
        "error": "this Tap was built without the Stream Deck driver (feature `device`; Linux needs libudev-dev)"}));
}

fn file() -> PathBuf {
    wbs_log::log_path().with_file_name("streamdeck.json")
}

fn save() {
    let v = { let g = lock(st()); json!({"page": g.page, "pages": g.pages}) };
    // written whole, then renamed over the old: a crash never leaves half a file
    let tmp = file().with_extension("json.new");
    let ok = std::fs::write(&tmp, serde_json::to_string_pretty(&v).unwrap_or_default()).and_then(|_| std::fs::rename(&tmp, file()));
    if let Err(e) = ok {
        wbs_log::warn("streamdeck", &format!("could not save {}: {e}", file().display()));
    }
}

/// The pages as they were saved (one of each the first time).
pub fn start() {
    let Some(v) = std::fs::read_to_string(file()).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return };
    let Some(a) = v["pages"].as_array().filter(|a| !a.is_empty()) else { return };
    let mut g = lock(st());
    g.pages = a.iter().take(MAX_PAGES).enumerate().map(|(n, p)| clean_page(p, n)).collect();
    g.page = (v["page"].as_u64().unwrap_or(0) as usize).min(g.pages.len() - 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_of_each_page_whole() {
        let p = default_pages();
        assert_eq!(p.len(), 3);
        for x in &p {
            assert_eq!(x["keys"].as_array().unwrap().len(), KEYS);
            assert_eq!(x["knobs"].as_array().unwrap().len(), KNOBS);
        }
        assert_eq!(p[0]["keys"][at(2, 1)]["path"], "coms/stn/3/talkback");
        assert_eq!(p[0]["keys"][at(2, 1)]["mode"], "momentary");
        assert_eq!(p[1]["knobs"][1]["path"], "faders/3/level");
    }

    #[test]
    fn a_page_from_the_editor_is_made_whole() {
        let p = clean_page(&json!({"name": "  ", "keys": [{"label": "A VERY LONG LABEL HERE", "path": "x/y", "mode": "bogus"}], "knobs": [{"path": ""}]}), 4);
        assert_eq!(p["name"], "PAGE 5");
        assert_eq!(p["keys"].as_array().unwrap().len(), KEYS);
        assert_eq!(p["keys"][0]["mode"], "latch");
        assert_eq!(p["keys"][0]["label"], "A VERY LONG ");
        assert!(p["keys"][1].is_null());
        assert!(p["knobs"][0].is_null());
    }

    #[test]
    fn pages_wrap_round() {
        go(-1);
        let (page, n) = { let g = lock(st()); (g.page, g.pages.len()) };
        assert_eq!(page, n - 1);
        go(0);
    }
}
