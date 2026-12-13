// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The pages: the three default pages (INTERCOM, CONSOLE, a blank page) and the clean-up of a page from the editor or
//! from the file.
//!
//! Why a separate file: the page data and its rules are one job. lib.rs holds the state and the actions, store.rs the file.
//!
//! Used by: lib.rs (the state, POST `pages` and `reset`), store.rs (the pages read from the file).

use crate::{COLS, KEYS, KNOBS};
use serde_json::{json, Map, Value};

/// Makes a key bound to `path`. Why: the default pages have many keys.
fn key(label: &str, path: &str, mode: &str) -> Value {
    json!({"label": label, "path": path, "mode": mode})
}
/// Makes a knob bound to `path`, scale 1. Why: the default pages have many knobs.
fn knob(label: &str, path: &str) -> Value {
    json!({"label": label, "path": path, "scale": 1.0})
}
/// Gives the index of a key on the page: column c (0 … 8), row r (0 … 3).
///
/// Why: the keys are kept row by row; the default pages place them by column and row.
fn at(c: usize, r: usize) -> usize {
    r * COLS + c
}

/// Gives the default pages: INTERCOM, CONSOLE, and a blank page to fill.
///
/// Why: the user asked for one page of each (user, 2026-12-12: "make one of each"). The Tap uses them at the first
/// start and after POST `reset`.
pub fn default_pages() -> Vec<Value> {
    // INTERCOM: the eight announcer turrets, two in each module (MIC ON latched, TALKBACK held). The knobs are their
    // speakers. The narrow module has the M451 talkback; its level and threshold are on knobs 5 and 6.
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

    // CONSOLE: faders 1 … 8, one column each (CH ON, SOLO, MASTER 1, MASTER 2). The knobs are their levels. The narrow
    // module has the monitor (MUTE, DIM, MONO, FOLLOW); its level and ceiling are on knobs 5 and 6.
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

/// Makes a page complete: a name, exactly 36 keys and 6 knobs (each an object with a path, or null).
///
/// Why: the editor and the file can give any JSON. The device and the actions need a page of the correct shape.
/// `n` is the page's index; it gives the name "PAGE n+1" when the name is empty.
pub(crate) fn clean_page(p: &Value, n: usize) -> Value {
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
}
