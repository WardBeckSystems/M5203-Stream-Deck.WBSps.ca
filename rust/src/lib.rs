// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! STREAM DECK: pages of keys and knobs bound to the Tap's parameters. The XTM (Ward-Beck XTM console) shows it as the CONTROL → STREAM DECK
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
//! (`wbs_plugin::params`: the same list that IS-07, IS-12, LOGIC and the API (Application Programming Interface) card read). Thus a key does what that
//! control does in each place where it shows:
//! - A key: boolean: LATCH (each press changes it) or MOMENTARY (on while held). Action: fires. Enum or text: sets `value`.
//! - A knob: number: each detent moves it by its step × `scale`. A push sets it to `home`, when it has one.
//!
//! Lit = the parameter is on (a boolean that is true, an enum at the key's value).
//!
//! This file holds the state, the actions and the API. Other files:
//! - pages.rs: the default pages and the clean-up of a page.
//! - store.rs: the settings in streamdeck.json beside the log.
//! - deck.rs: the USB (Universal Serial Bus) device (feature `device`).
//! - font.rs: the 5 × 7 dot-matrix font for the device.
//! - plugin.rs: the plugin that connects the crate to the Tap host.
//!
//! API:
//! - GET  /api/streamdeck: {page, pages: [{name, keys: [36 × key|null], knobs: [6 × knob|null]}], device}
//! - POST /api/streamdeck: {"page": 2}: the page shown (here and on the device).
//! - POST /api/streamdeck: {"press": {"key": 0, "down": true}}: a key pressed or released (the face and the device).
//!   A key acts by its `mode`: `latch` (each press turns it over), `momentary` (on while held), `tap_or_hold` (a tap
//!   latches, a hold is momentary: held.rs), `action`, `set`.
//! - POST /api/streamdeck: {"turn": {"knob": 0, "by": 1}}: a knob turned (detents); {"turn": {"knob": 0, "push": true}}.
//! - POST /api/streamdeck: {"pages": [...]}: all the pages of the editor.
//! - POST /api/streamdeck: {"push": true}: PUSH TO STREAM DECK: find the device and drive it.

#[cfg(feature = "device")]
mod deck;
pub mod font;
mod held;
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
pub const COLUMNS: usize = 9;
/// The rows of keys on the Stream Deck + XL. Why: see COLUMNS.
pub const ROWS: usize = 4;
/// The keys on a page (36). Why: each page has exactly this number of keys.
pub const KEYS: usize = COLUMNS * ROWS;
/// The knobs on a page. Why: the Stream Deck + XL has 6 knobs.
pub const KNOBS: usize = 6;
/// The maximum number of pages kept. Why: a limit for the file, the editor and the `streamdeck/page` parameter.
pub const MOST_PAGES: usize = 64;

/// Locks a mutex, also after a panic in another thread. Why: one panic must not stop the rack.
pub(crate) fn lock<Guarded>(mutex: &Mutex<Guarded>) -> MutexGuard<'_, Guarded> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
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
    revision: u64,
    /// The keys that are down now, by key number, with what each press noted. Why: the release acts on the key that
    /// went down, also when the page changed during the hold.
    held: std::collections::HashMap<usize, held::Held>,
}

/// Gives the rack's one state (the default pages at the first call). Why: all parts share it.
fn rack_state() -> &'static Mutex<State> {
    static RACK_STATE: OnceLock<Mutex<State>> = OnceLock::new();
    RACK_STATE.get_or_init(|| Mutex::new(State { page: 0, pages: default_pages(), device: json!({"found": false, "pushed": false, "kind": "", "serial": "", "error": ""}), revision: 0, held: Default::default() }))
}

/// Gives what a key or a knob shows now: its parameter's value, and whether a key is lit.
///
/// Why: the face and the device show the live state of the bound control.
fn shown(control: &Value) -> (Value, bool) {
    let Some(path) = control["path"].as_str() else { return (Value::Null, false) };
    let value = wbs_plugin::params::value(path);
    let lit = match (&value, &control["value"]) {
        (Value::Bool(is_on), _) => *is_on,
        (current, want) if !want.is_null() => current == want,
        _ => false,
    };
    (value, lit)
}

/// Gives the page shown with the values of its keys and knobs.
///
/// Why: the face (GET /api/streamdeck/values) and the device draw from this.
pub fn page_now() -> Value {
    let (page, page_shown) = { let state = lock(rack_state()); (state.page, state.pages.get(state.page).cloned().unwrap_or(Value::Null)) };
    let keys: Vec<Value> = (0..KEYS).map(|key_index| { let (value, lit) = shown(&page_shown["keys"][key_index]); json!({"value": value, "lit": lit}) }).collect();
    let knobs: Vec<Value> = (0..KNOBS).map(|knob_index| json!({"value": shown(&page_shown["knobs"][knob_index]).0})).collect();
    json!({"page": page, "keys": keys, "knobs": knobs})
}

/// GET /api/streamdeck: the pages, the page shown, the device and the shape of the deck.
///
/// Why: the face reads it each second, and each POST gives it as the reply.
pub fn status() -> Value {
    let state = lock(rack_state());
    json!({"page": state.page, "pages": state.pages, "device": state.device, "cols": COLUMNS, "rows": ROWS, "knobs": KNOBS, "rev": state.revision,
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
fn parameter(path: &str) -> Option<wbs_plugin::params::Parameter> {
    wbs_plugin::params::find(path).map(|entry| entry.param)
}

/// The parameters that are a command with a lamp: each press sends true. `latch` sends the opposite of the lamp, so on SOLO
/// CLEAR (lit while a SOLO, PFL or AFL key is in) it would send false and clear nothing.
const COMMANDS_WITH_A_LAMP: [&str; 1] = ["faders/listen_clear"];

/// Gives how a key on `path` acts: its own `mode` (none: latch), and always momentary on a command with a lamp.
/// A mode that this Tap does not know is read as latch (pages.rs), so a page from a newer Tap still loads.
///
/// Why: the press, the page from the editor and a saved file must agree.
pub(crate) fn key_mode<'a>(path: &str, mode: Option<&'a str>) -> &'a str {
    if COMMANDS_WITH_A_LAMP.contains(&path) {
        return "momentary";
    }
    mode.unwrap_or("latch")
}

/// A key pressed (down) or released: the bound control does its action.
///
/// Why: the face and the device send presses here. Errors: no parameter at the key's path.
pub fn press(key_index: usize, down: bool) -> Result<(), String> {
    press_at(key_index, down, std::time::Instant::now())
}

/// Does `press` at the time `now`. Why: the tests give the time, so that a tap and a hold need no wait.
pub(crate) fn press_at(key_index: usize, down: bool, now: std::time::Instant) -> Result<(), String> {
    if !down {
        // The release belongs to the key that went down, not to the key of the page shown now.
        let noted = lock(rack_state()).held.remove(&key_index);
        let result = match noted.and_then(|held| held.at_release(now).then_some(held.path)) {
            Some(path) => wbs_plugin::params::set(&path, &json!(false)).map(|_| ()),
            None => Ok(()),
        };
        bump();
        return result;
    }
    let key = { let state = lock(rack_state()); state.pages.get(state.page).map(|page| page["keys"][key_index].clone()).unwrap_or(Value::Null) };
    let Some(path) = key["path"].as_str() else { return Ok(()) };
    let bound = parameter(path).ok_or_else(|| format!("no parameter {path}"))?;
    use wbs_plugin::params::Kind;
    let mode = key_mode(path, key["mode"].as_str());
    let result = match (&bound.kind, held::Manner::of(mode)) {
        (Kind::Action, _) => wbs_plugin::params::set(path, &Value::Null).map(|_| ()),
        (Kind::Bool, Some(manner)) => {
            let was_lit = wbs_plugin::params::value(path).as_bool().unwrap_or(false);
            // A second down with no release between (a key that repeats) is the same press.
            let is_new = { let mut state = lock(rack_state()); let is_new = !state.held.contains_key(&key_index); state.held.entry(key_index).or_insert(held::Held { path: path.to_string(), manner, was_lit, at: now }); is_new };
            if is_new && manner.turns_on_at_press(was_lit) { wbs_plugin::params::set(path, &json!(true)).map(|_| ()) } else { Ok(()) }
        }
        (Kind::Bool, None) => {
            let now_on = wbs_plugin::params::value(path).as_bool().unwrap_or(false);
            wbs_plugin::params::set(path, &json!(!now_on)).map(|_| ())
        }
        (_, _) if !key["value"].is_null() => wbs_plugin::params::set(path, &key["value"]).map(|_| ()),
        _ => Ok(()),
    };
    bump();
    result
}

/// Lets go of every key that is down, as when the pointer or the device went away: a held key goes off, but a key
/// that was latched before its press stays on.
///
/// Why: an unplugged deck sends no release; a listen key or a microphone must not stay on because of that.
#[cfg_attr(not(feature = "device"), allow(dead_code))]
pub(crate) fn release_all() {
    let noted: Vec<held::Held> = lock(rack_state()).held.drain().map(|(_, held)| held).collect();
    for held in noted {
        if held.at_cancel() {
            let _ = wbs_plugin::params::set(&held.path, &json!(false));
        }
    }
    bump();
}

/// A knob turned by `by` detents (its step × scale each), or pushed (back to its home).
///
/// Why: the face and the device send turns here. Errors: no parameter, or a parameter that is not a number.
pub fn turn(knob_index: usize, by: f64, push: bool) -> Result<(), String> {
    let knob = { let state = lock(rack_state()); state.pages.get(state.page).map(|page| page["knobs"][knob_index].clone()).unwrap_or(Value::Null) };
    let Some(path) = knob["path"].as_str() else { return Ok(()) };
    let bound = parameter(path).ok_or_else(|| format!("no parameter {path}"))?;
    let wbs_plugin::params::Kind::Number { min: lowest, max: highest, step, .. } = bound.kind else { return Err(format!("{path} is not a number")) };
    let to = if push {
        match knob["home"].as_f64() { Some(home) => home, None => return Ok(()) }
    } else {
        let now = wbs_plugin::params::value(path).as_f64().unwrap_or(lowest);
        let step = if step > 0.0 { step } else { (highest - lowest) / 100.0 };
        (now + by * step * knob["scale"].as_f64().unwrap_or(1.0)).clamp(lowest, highest)
    };
    let result = wbs_plugin::params::set(path, &json!(to)).map(|_| ());
    bump();
    result
}

/// Increases the revision. Why: the device draws again at each change.
pub(crate) fn bump() {
    lock(rack_state()).revision += 1;
}

/// Gives the revision. Why: the device thread compares it to see a change.
#[cfg_attr(not(feature = "device"), allow(dead_code))]
pub(crate) fn revision() -> u64 {
    lock(rack_state()).revision
}

/// Sets the device state (the face's PUSH lamp) and increases the revision. Why: deck.rs and `push` report the device here.
pub(crate) fn set_device(device: Value) {
    let mut state = lock(rack_state());
    state.device = device;
    state.revision += 1;
}

/// Shows page `page` (it wraps round at each end).
///
/// Why: POST `page`, the PAGES wheel and a swipe on the device's strip change the page.
pub fn go(page: i64) {
    let mut state = lock(rack_state());
    let page_count = state.pages.len().max(1) as i64;
    state.page = page.rem_euclid(page_count) as usize;
    state.revision += 1;
}

/// Gives the page shown: its name, its 36 keys and 6 knobs. Why: the device draws them.
#[cfg_attr(not(feature = "device"), allow(dead_code))]
pub(crate) fn current() -> Value {
    let state = lock(rack_state());
    state.pages.get(state.page).cloned().unwrap_or(Value::Null)
}

/// Applies one POST /api/streamdeck. The reply is the rack (`status`).
///
/// Why: plugin.rs sends each POST here. Errors: an empty `pages`, a key or knob out of range, a failed action.
pub fn post(body: &Map<String, Value>) -> Result<Value, String> {
    if let Some(posted_pages) = body.get("pages").and_then(Value::as_array) {
        if posted_pages.is_empty() {
            return Err("pages: at least one".into());
        }
        let pages: Vec<Value> = posted_pages.iter().take(MOST_PAGES).enumerate().map(|(page_index, page)| clean_page(page, page_index)).collect();
        let mut state = lock(rack_state());
        state.page = state.page.min(pages.len() - 1);
        state.pages = pages;
        state.revision += 1;
        drop(state);
        save();
    }
    if let Some(page) = body.get("page").and_then(Value::as_i64) {
        go(page);
        save();
    }
    if let Some(pressed) = body.get("press") {
        let key_index = pressed["key"].as_u64().filter(|index| (*index as usize) < KEYS).ok_or("press.key: 0 … 35")? as usize;
        press(key_index, pressed["down"].as_bool().unwrap_or(true))?;
    }
    if let Some(turned) = body.get("turn") {
        let knob_index = turned["knob"].as_u64().filter(|index| (*index as usize) < KNOBS).ok_or("turn.knob: 0 … 5")? as usize;
        turn(knob_index, turned["by"].as_f64().unwrap_or(0.0), turned["push"].as_bool().unwrap_or(false))?;
    }
    if body.get("reset").and_then(Value::as_bool) == Some(true) {
        let mut state = lock(rack_state());
        state.pages = default_pages();
        state.page = 0;
        state.revision += 1;
        drop(state);
        save();
    }
    if body.get("push").and_then(Value::as_bool) == Some(true) {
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
        let (page, page_count) = { let state = lock(rack_state()); (state.page, state.pages.len()) };
        assert_eq!(page, page_count - 1);
        go(0);
    }

    /// The release acts on the key that went down: a page change during the hold does not release the key of the new
    /// page, and an unplugged deck lets go of every held key.
    #[test]
    fn a_release_uses_the_note_of_its_press() {
        let down = std::time::Instant::now();
        let note = |was_lit| held::Held { path: "no-such/7/pfl".into(), manner: held::Manner::TapOrHold, was_lit, at: down };
        lock(rack_state()).held.insert(35, note(false));
        go(1);
        // A hold: the release sets the noted path (which is not a parameter here, so the set says its name).
        let failure = press_at(35, false, down + std::time::Duration::from_millis(301)).unwrap_err();
        assert!(failure.contains("no-such/7/pfl"), "{failure}");
        assert!(lock(rack_state()).held.is_empty());
        // A tap: nothing is sent at the release.
        lock(rack_state()).held.insert(35, note(false));
        assert!(press_at(35, false, down + std::time::Duration::from_millis(299)).is_ok());
        // A release with no press before it (the Tap started while a key was down) does nothing.
        assert!(press_at(35, false, down).is_ok());
        // Unplugged: every note goes.
        lock(rack_state()).held.insert(34, note(true));
        lock(rack_state()).held.insert(35, note(false));
        release_all();
        assert!(lock(rack_state()).held.is_empty());
        go(0);
    }
}
