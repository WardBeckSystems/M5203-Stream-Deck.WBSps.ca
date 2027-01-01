// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The pages: the three default pages (INTERCOM, CONSOLE, PFL AFL) and the clean-up of a page from the editor or
//! from the file.
//!
//! Why a separate file: the page data and its rules are one job. lib.rs holds the state and the actions, store.rs the file.
//!
//! Used by: lib.rs (the state, POST `pages` and `reset`), store.rs (the pages read from the file).

use crate::{COLUMNS, KEYS, KNOBS};
use serde_json::{json, Map, Value};

/// Makes a key bound to `path`. Why: the default pages have many keys.
fn key(label: &str, path: &str, mode: &str) -> Value {
    json!({"label": label, "path": path, "mode": mode})
}
/// Makes a knob bound to `path`, scale 1. Why: the default pages have many knobs.
fn knob(label: &str, path: &str) -> Value {
    json!({"label": label, "path": path, "scale": 1.0})
}
/// Gives the index of a key on the page: column (0 … 8), row (0 … 3).
///
/// Why: the keys are kept row by row; the default pages place them by column and row.
fn at(column: usize, row: usize) -> usize {
    row * COLUMNS + column
}

/// Gives the default pages: INTERCOM, CONSOLE and PFL AFL (with room to fill).
///
/// Why: the user asked for one page of each (user, 2026-12-12: "make one of each"). The Tap uses them at the first
/// start and after POST `reset`.
pub fn default_pages() -> Vec<Value> {
    // INTERCOM: the eight announcer turrets, two in each module (`MIC ON` latched, TALKBACK held). The knobs are their
    // speakers. The narrow module has the M451 talkback; its level and threshold are on knobs 5 and 6.
    let mut keys = vec![Value::Null; KEYS];
    for station in 1..=8usize {
        let column = station - 1;
        keys[at(column, 0)] = key(&format!("MIC {station}"), &format!("coms/stn/{station}/mic"), "latch");
        keys[at(column, 1)] = key(&format!("TB {station}"), &format!("coms/stn/{station}/talkback"), "momentary");
    }
    keys[at(8, 0)] = key("OP TALK", "coms/talkback/op", "momentary");
    keys[at(8, 1)] = key("PROD TALK", "coms/talkback/prod", "momentary");
    keys[at(8, 2)] = key("SLATE", "coms/talkback/slate", "momentary");
    keys[at(8, 3)] = key("ALL OFF", "coms/talkback/all/off", "action");
    let mut knobs = vec![Value::Null; KNOBS];
    for knob_index in 0..4usize {
        knobs[knob_index] = knob(&format!("SPK {}", 2 * knob_index + 1), &format!("coms/stn/{}/speaker", 2 * knob_index + 1));
    }
    knobs[4] = knob("TB LEVEL", "coms/talkback/level");
    knobs[5] = knob("TB THRESH", "coms/talkback/threshold");
    let intercom = json!({"name": "INTERCOM", "keys": keys, "knobs": knobs});

    // CONSOLE: faders 1 … 8, one column each (`CH ON`, SOLO, MASTER 1, MASTER 2). The knobs are their levels. The narrow
    // module has the monitor (MUTE, DIM, MONO, FOLLOW); its level and ceiling are on knobs 5 and 6.
    let mut keys = vec![Value::Null; KEYS];
    for fader in 1..=8usize {
        let column = fader - 1;
        keys[at(column, 0)] = key(&format!("ON {fader}"), &format!("faders/{fader}/on"), "latch");
        keys[at(column, 1)] = key(&format!("SOLO {fader}"), &format!("faders/{fader}/solo"), "tap_or_hold");
        keys[at(column, 2)] = key(&format!("M1 {fader}"), &format!("faders/{fader}/m1"), "latch");
        keys[at(column, 3)] = key(&format!("M2 {fader}"), &format!("faders/{fader}/m2"), "latch");
    }
    keys[at(8, 0)] = key("MUTE", "headphones/mute", "latch");
    keys[at(8, 1)] = key("DIM", "headphones/dim", "latch");
    keys[at(8, 2)] = key("MONO", "headphones/mono", "latch");
    keys[at(8, 3)] = key("FOLLOW", "headphones/follow", "latch");
    let mut knobs = vec![Value::Null; KNOBS];
    for knob_index in 0..4usize {
        knobs[knob_index] = knob(&format!("FADER {}", 2 * knob_index + 1), &format!("faders/{}/level", 2 * knob_index + 1));
    }
    knobs[4] = knob("HP LEVEL", "headphones/level");
    knobs[5] = knob("HP CEILING", "headphones/ceiling");
    let console = json!({"name": "CONSOLE", "keys": keys, "knobs": knobs});

    // PFL AFL: the listen keys beside SOLO of the console page, faders 1 … 8 (PFL is pre-fader listen, AFL after-fader
    // listen). The CONSOLE page has no free row for them. The knobs are the levels of the same faders.
    let mut keys = vec![Value::Null; KEYS];
    for fader in 1..=8usize {
        let column = fader - 1;
        keys[at(column, 0)] = key(&format!("PFL {fader}"), &format!("faders/{fader}/pfl"), "tap_or_hold");
        keys[at(column, 1)] = key(&format!("AFL {fader}"), &format!("faders/{fader}/afl"), "tap_or_hold");
        keys[at(column, 2)] = key(&format!("SOLO {fader}"), &format!("faders/{fader}/solo"), "tap_or_hold");
    }
    // SOLO CLEAR, on the narrow module: each press sends true, which puts every SOLO, PFL and AFL key out (XTM (Ward-Beck
    // XTM console) issue 404). The key is lit while one of them is in.
    keys[at(8, 0)] = key("SOLO CLEAR", "faders/listen_clear", "momentary");
    let listen = json!({"name": "PFL AFL", "keys": keys, "knobs": console["knobs"].clone()});
    vec![intercom, console, listen]
}

/// Makes a page complete: a name, exactly 36 keys and 6 knobs (each an object with a path, or null).
///
/// Why: the editor and the file can give any JSON (JavaScript Object Notation). The device and the actions need a page
/// of the correct shape. `page_index` gives the name "PAGE `page_index` + 1" when the name is empty.
pub(crate) fn clean_page(page: &Value, page_index: usize) -> Value {
    let name = page["name"].as_str().map(str::trim).filter(|text| !text.is_empty()).map(|text| text.chars().take(16).collect::<String>()).unwrap_or_else(|| format!("PAGE {}", page_index + 1));
    let one = |control: &Value, knob: bool| -> Value {
        let Some(path) = control["path"].as_str().filter(|text| !text.is_empty()) else { return Value::Null };
        let label: String = control["label"].as_str().unwrap_or("").chars().take(12).collect();
        let mut cleaned = Map::new();
        cleaned.insert("label".into(), json!(label));
        cleaned.insert("path".into(), json!(path));
        if knob {
            cleaned.insert("scale".into(), json!(control["scale"].as_f64().filter(|scale| *scale > 0.0).unwrap_or(1.0)));
            if let Some(home) = control["home"].as_f64() {
                cleaned.insert("home".into(), json!(home));
            }
        } else {
            let mode = control["mode"].as_str().filter(|mode| matches!(*mode, "latch" | "momentary" | "tap_or_hold" | "action" | "set")).unwrap_or("latch");
            cleaned.insert("mode".into(), json!(crate::key_mode(path, Some(mode))));
            if !control["value"].is_null() {
                cleaned.insert("value".into(), control["value"].clone());
            }
        }
        Value::Object(cleaned)
    };
    let list = |controls: &Value, length: usize, knob: bool| -> Vec<Value> { (0..length).map(|index| one(&controls[index], knob)).collect() };
    json!({"name": name, "keys": list(&page["keys"], KEYS, false), "knobs": list(&page["knobs"], KNOBS, true)})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_of_each_page_whole() {
        let pages = default_pages();
        assert_eq!(pages.len(), 3);
        for page in &pages {
            assert_eq!(page["keys"].as_array().unwrap().len(), KEYS);
            assert_eq!(page["knobs"].as_array().unwrap().len(), KNOBS);
        }
        assert_eq!(pages[0]["keys"][at(2, 1)]["path"], "coms/stn/3/talkback");
        assert_eq!(pages[0]["keys"][at(2, 1)]["mode"], "momentary");
        assert_eq!(pages[1]["knobs"][1]["path"], "faders/3/level");
        // The listen keys: a tap latches, a hold is momentary. The other keys of the console page still latch.
        assert_eq!((pages[1]["keys"][at(0, 1)]["path"].as_str(), pages[1]["keys"][at(0, 1)]["mode"].as_str()), (Some("faders/1/solo"), Some("tap_or_hold")));
        assert_eq!(pages[1]["keys"][at(0, 0)]["mode"], "latch");
        for row in 0..3 {
            assert_eq!(pages[2]["keys"][at(4, row)]["mode"], "tap_or_hold");
        }
        // SOLO CLEAR is a command with a lamp: a press always sends true, also while the key is lit.
        let clear = &pages[2]["keys"][at(8, 0)];
        assert_eq!((clear["path"].as_str(), clear["mode"].as_str()), (Some("faders/listen_clear"), Some("momentary")));
        assert!(crate::held::Manner::of("momentary").is_some_and(|manner| manner.turns_on_at_press(true)));
    }

    /// A saved page keeps the mode of each key: `tap_or_hold` is kept, and an older page with `latch` stays `latch`.
    #[test]
    fn a_saved_page_keeps_its_modes() {
        let page = clean_page(&json!({"keys": [{"path": "faders/1/pfl", "mode": "tap_or_hold"}, {"path": "faders/1/afl", "mode": "latch"}]}), 0);
        assert_eq!((page["keys"][0]["mode"].as_str(), page["keys"][1]["mode"].as_str()), (Some("tap_or_hold"), Some("latch")));
    }

    /// A SOLO CLEAR key is momentary whatever was asked: a latch key would send false while its lamp is lit, and clear nothing.
    #[test]
    fn solo_clear_is_momentary() {
        let page = clean_page(&json!({"keys": [{"path": "faders/listen_clear", "mode": "latch"}, {"path": "faders/1/solo"}]}), 0);
        assert_eq!(page["keys"][0]["mode"], "momentary");
        assert_eq!(page["keys"][1]["mode"], "latch");
        assert_eq!(crate::key_mode("faders/listen_clear", None), "momentary");
        assert_eq!(crate::key_mode("faders/1/solo", None), "latch");
    }

    #[test]
    fn a_page_from_the_editor_is_made_whole() {
        let page = clean_page(&json!({"name": "  ", "keys": [{"label": "A VERY LONG LABEL HERE", "path": "x/y", "mode": "bogus"}], "knobs": [{"path": ""}]}), 4);
        assert_eq!(page["name"], "PAGE 5");
        assert_eq!(page["keys"].as_array().unwrap().len(), KEYS);
        assert_eq!(page["keys"][0]["mode"], "latch");
        assert_eq!(page["keys"][0]["label"], "A VERY LONG ");
        assert!(page["keys"][1].is_null());
        assert!(page["knobs"][0].is_null());
    }
}
