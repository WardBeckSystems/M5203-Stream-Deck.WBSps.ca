// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! STREAM DECK: pages of keys and knobs bound to the Tap's parameters. The XTM shows it as the CONTROL → STREAM DECK
//! rack.
//!
//! Why: the user asked for it (user, 2026-12-12: "under control, I would like a new rack called STREAM DECK", "a panel
//! that is page 1 … made up of modes 2 buttons wide … 4 tall a little screen and a knob", "make one of each and then
//! make an editor … a bunch of pages with a scroll wheel like the presets in the logic", "there will need to be a PUSH
//! TO STREAM DECK").
//!
//! A page is the face of the Stream Deck + XL: 9 columns × 4 rows of keys (36, row by row) and 6 knobs. Each knob has
//! its part of the screen above it. The XTM shows a page as four modules two keys wide and one module one key wide
//! (9 columns), with the knobs below them. Each key and each knob is bound to one of the Tap's parameters
//! (wbs_plugin::params: the same list that IS-07, IS-12, LOGIC and the API card read). Thus a key does what that
//! control does in each place where it shows:
//! - A key: bool: LATCH (each press changes it) or MOMENTARY (on while held). Action: fires. Enum or text: sets `value`.
//! - A knob: number: each detent moves it by its step × `scale`. A push sets it to `home`, when it has one.
//!
//! Lit = the parameter is on (a bool that is true, an enum at the key's value).
//!
//! This file holds the state, the actions and the API. Other files:
//! - pages.rs: the default pages and the clean-up of a page.
//! - store.rs: the settings in streamdeck.json beside the log.
//! - deck.rs: the USB device (feature `device`).
//! - font.rs: the 5 × 7 dot-matrix font for the device.
//! - plugin.rs: the plugin that connects the crate to the Tap host.
//!
//! API:
//! - GET  /api/streamdeck: {page, pages: [{name, keys: [36 × key|null], knobs: [6 × knob|null]}], device}
//! - POST /api/streamdeck: {"page": 2}: the page shown (here and on the device).
//! - POST /api/streamdeck: {"press": {"key": 0, "down": true}}: a key pressed or released (the face and the device).
//! - POST /api/streamdeck: {"turn": {"knob": 0, "by": 1}}: a knob turned (detents); {"turn": {"knob": 0, "push": true}}.
//! - POST /api/streamdeck: {"pages": [...]}: all the pages of the editor.
//! - POST /api/streamdeck: {"push": true}: PUSH TO STREAM DECK: find the device and drive it.

#[cfg(feature = "device")]
mod deck;
pub mod font;
mod pages;
mod plugin;
mod store;
pub use pages::default_pages;
pub use plugin::plug;
pub use store::start;

use pages::clean_page;
use serde_json::{json, Map, Value};
use std::sync::{Mutex, MutexGuard, OnceLock};
use store::save;

/// The columns of keys on the Stream Deck + XL. Why: the page, the face and the device use 9 × 4 keys.
pub const COLS: usize = 9;
/// The rows of keys on the Stream Deck + XL. Why: see COLS.
pub const ROWS: usize = 4;
/// The keys on a page (36). Why: each page has exactly this number of keys.
pub const KEYS: usize = COLS * ROWS;
/// The knobs on a page. Why: the Stream Deck + XL has 6 knobs.
pub const KNOBS: usize = 6;
/// The maximum number of pages kept. Why: a limit for the file, the editor and the `streamdeck/page` parameter.
pub const MAX_PAGES: usize = 64;

/// Locks a mutex, also after a panic in another thread. Why: one panic must not stop the rack.
pub(crate) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The pages, the page shown and the device.
///
/// Why: the API, the device thread and the file share this state through one mutex.
struct State {
    page: usize,
    pages: Vec<Value>,
    /// The device: found, kind, serial, error (the face's PUSH lamp).
    device: Value,
    /// Increased at each change that the device must draw again.
    rev: u64,
}

/// Gives the rack's one state (the default pages at the first call). Why: all parts share it.
fn st() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(State { page: 0, pages: default_pages(), device: json!({"found": false, "pushed": false, "kind": "", "serial": "", "error": ""}), rev: 0 }))
}

/// Gives what a key or a knob shows now: its parameter's value, and whether a key is lit.
///
/// Why: the face and the device show the live state of the bound control.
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

/// Gives the page shown with the values of its keys and knobs.
///
/// Why: the face (GET /api/streamdeck/values) and the device draw from this.
pub fn page_now() -> Value {
    let (page, p) = { let g = lock(st()); (g.page, g.pages.get(g.page).cloned().unwrap_or(Value::Null)) };
    let keys: Vec<Value> = (0..KEYS).map(|i| { let (v, lit) = shown(&p["keys"][i]); json!({"value": v, "lit": lit}) }).collect();
    let knobs: Vec<Value> = (0..KNOBS).map(|i| json!({"value": shown(&p["knobs"][i]).0})).collect();
    json!({"page": page, "keys": keys, "knobs": knobs})
}

/// GET /api/streamdeck: the pages, the page shown, the device and the shape of the deck.
///
/// Why: the face reads it each second, and each POST gives it as the reply.
pub fn status() -> Value {
    let g = lock(st());
    json!({"page": g.page, "pages": g.pages, "device": g.device, "cols": COLS, "rows": ROWS, "knobs": KNOBS, "rev": g.rev,
           "device_driver": cfg!(feature = "device")})
}

/// GET /api/streamdeck/values: the values that the face polls (a small reply: only the page shown).
///
/// Why: the face polls it four times each second, so it must be quick.
pub fn values() -> Value {
    wbs_plugin::params::want(); // Somebody looks: the registry reads at its quick rate.
    page_now()
}

/// Gives the parameter at `path`. Why: `press` and `turn` need its kind and its range.
fn param(path: &str) -> Option<wbs_plugin::params::Param> {
    wbs_plugin::params::find(path).map(|e| e.param)
}

/// A key pressed (down) or released: the bound control does its action.
///
/// Why: the face and the device send presses here. Errors: no parameter at the key's path.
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

/// A knob turned by `by` detents (its step × scale each), or pushed (back to its home).
///
/// Why: the face and the device send turns here. Errors: no parameter, or a parameter that is not a number.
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

/// Increases the revision. Why: the device draws again at each change.
pub(crate) fn bump() {
    lock(st()).rev += 1;
}

/// Gives the revision. Why: the device thread compares it to see a change.
#[cfg_attr(not(feature = "device"), allow(dead_code))]
pub(crate) fn rev() -> u64 {
    lock(st()).rev
}

/// Sets the device state (the face's PUSH lamp) and increases the revision. Why: deck.rs and `push` report the device here.
pub(crate) fn set_device(d: Value) {
    let mut g = lock(st());
    g.device = d;
    g.rev += 1;
}

/// Shows page `page` (it wraps round at each end).
///
/// Why: POST `page`, the PAGES wheel and a swipe on the device's strip change the page.
pub fn go(page: i64) {
    let mut g = lock(st());
    let n = g.pages.len().max(1) as i64;
    g.page = page.rem_euclid(n) as usize;
    g.rev += 1;
}

/// Gives the page shown: its name, its 36 keys and 6 knobs. Why: the device draws them.
#[cfg_attr(not(feature = "device"), allow(dead_code))]
pub(crate) fn current() -> Value {
    let g = lock(st());
    g.pages.get(g.page).cloned().unwrap_or(Value::Null)
}

/// Applies one POST /api/streamdeck. The reply is the rack (`status`).
///
/// Why: plugin.rs sends each POST here. Errors: an empty `pages`, a key or knob out of range, a failed action.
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

/// PUSH TO STREAM DECK: finds the device and drives it with the pages.
///
/// Why: the user asked for "a PUSH TO STREAM DECK". A build without the driver (no feature `device`) says so in the device state.
fn push() {
    #[cfg(feature = "device")]
    deck::push();
    #[cfg(not(feature = "device"))]
    set_device(json!({"found": false, "pushed": false, "kind": "", "serial": "",
        "error": "this Tap was built without the Stream Deck driver (feature `device`; Linux needs libudev-dev)"}));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_wrap_round() {
        go(-1);
        let (page, n) = { let g = lock(st()); (g.page, g.pages.len()) };
        assert_eq!(page, n - 1);
        go(0);
    }
}
