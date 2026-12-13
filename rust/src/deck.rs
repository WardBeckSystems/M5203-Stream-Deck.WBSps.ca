// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! PUSH TO STREAM DECK: the Tap drives the first Elgato Stream Deck on USB (elgato-streamdeck, MPL-2.0, as a library).
//!
//! - Each key draws its label in the XTM's dot matrix: red, or green and lit while the control that it drives is on.
//! - The screen strip of the Plus and the Plus XL shows the name (yellow) and the value (green) of each knob.
//! - Keys, knobs and taps on the strip come back as presses and turns, the same as from the face (crate::press,
//!   crate::turn). A swipe on the strip changes the page.
//!
//! The device takes its keys row by row from the top left of the page's 9 × 4. A 5 × 3 deck shows the first five
//! columns and three rows. The + XL takes its strip as a 1200 × 100 region, with the picture turned 90° to the left
//! (as the talktome headless client found, Apache-2.0).
//!
//! Why a separate file: the USB code builds only with the feature `device` (Linux needs libudev-dev). Used by: lib.rs
//! (`push`).

use elgato_streamdeck::images::{convert_image_with_format, ImageRect};
use elgato_streamdeck::info::Kind;
use elgato_streamdeck::{list_devices, new_hidapi, DeviceStateUpdate, StreamDeck};
use image::{DynamicImage, Rgb, RgbImage};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// True while the device thread runs. Why: a second PUSH must not start a second thread.
static RUNNING: AtomicBool = AtomicBool::new(false);

/// The red screen: (lit dot, unlit dot). Why: the XTM's red dot-matrix colours.
const RED: (Rgb<u8>, Rgb<u8>) = (Rgb([255, 59, 47]), Rgb([46, 10, 8]));
/// The green screen: (lit dot, unlit dot). Why: a lit key and the knob values.
const GREEN: (Rgb<u8>, Rgb<u8>) = (Rgb([74, 222, 128]), Rgb([8, 34, 16]));
/// The yellow screen: (lit dot, unlit dot). Why: the knob names (yellow = user label).
const YELLOW: (Rgb<u8>, Rgb<u8>) = (Rgb([250, 204, 21]), Rgb([40, 32, 4]));

/// Sets the device state to not found, with the error. Why: the face's PUSH lamp shows the error.
fn fail(e: impl std::fmt::Display) {
    crate::set_device(json!({"found": false, "pushed": false, "kind": "", "serial": "", "error": e.to_string()}));
}

/// Finds the device and runs it in a thread (only one thread: a second PUSH while it runs draws it again).
///
/// Why: POST `push` (PUSH TO STREAM DECK) calls it through crate::push.
pub fn push() {
    crate::bump();
    if RUNNING.swap(true, Ordering::AcqRel) {
        return;
    }
    std::thread::Builder::new().name("streamdeck".into()).spawn(|| {
        run();
        RUNNING.store(false, Ordering::Release);
    }).ok();
}

/// Opens the device, then reads its input and draws the page until the device goes away.
///
/// Why: the device thread's loop. The device draws again at each change and four times each second for the values.
fn run() {
    let hid = match new_hidapi() {
        Ok(h) => h,
        Err(e) => return fail(format!("USB HID: {e}")),
    };
    let Some((kind, serial)) = list_devices(&hid).into_iter().next() else {
        return fail("no Stream Deck on USB (Linux: the udev rule for vendor 0fd9 lets the Tap open it)");
    };
    let d = match StreamDeck::connect(&hid, kind, &serial) {
        #[allow(clippy::arc_with_non_send_sync)] // One thread only: get_reader() needs an Arc.
        Ok(d) => Arc::new(d),
        Err(e) => return fail(format!("{kind:?} {serial}: {e}")),
    };
    let _ = d.set_brightness(80);
    crate::set_device(json!({"found": true, "pushed": true, "kind": format!("{kind:?}"), "serial": serial, "error": ""}));
    wbs_log::info("streamdeck", &format!("driving the {kind:?} {serial}"));
    let reader = d.get_reader();
    let cols = kind.column_count().max(1) as usize;
    let mut drawn: Vec<String> = vec![String::new(); kind.key_count() as usize];
    let mut strip = String::new();
    let mut seen_rev = u64::MAX;
    let mut last_draw = Instant::now() - Duration::from_secs(1);
    loop {
        // The input: keys, knobs, the strip.
        match reader.read(Some(Duration::from_millis(50))) {
            Ok(updates) => {
                for u in updates {
                    match u {
                        DeviceStateUpdate::ButtonDown(k) | DeviceStateUpdate::ButtonUp(k) => {
                            let down = matches!(u, DeviceStateUpdate::ButtonDown(_));
                            let (c, r) = (k as usize % cols, k as usize / cols);
                            if c < crate::COLS && r < crate::ROWS {
                                let _ = crate::press(r * crate::COLS + c, down);
                            }
                        }
                        DeviceStateUpdate::EncoderTwist(e, by) if (e as usize) < crate::KNOBS => {
                            let _ = crate::turn(e as usize, by as f64, false);
                        }
                        DeviceStateUpdate::EncoderDown(e) if (e as usize) < crate::KNOBS => {
                            let _ = crate::turn(e as usize, 0.0, true);
                        }
                        DeviceStateUpdate::TouchScreenSwipe(from, to) => {
                            let page = crate::status()["page"].as_i64().unwrap_or(0);
                            crate::go(if to.0 < from.0 { page + 1 } else { page - 1 });
                        }
                        _ => {}
                    }
                }
            }
            Err(e) => {
                // Unplugged: report it. A new PUSH finds the device again.
                wbs_log::warn("streamdeck", &format!("the Stream Deck went away: {e}"));
                return fail(format!("the Stream Deck went away: {e}"));
            }
        }
        // Draw what changed: at each change, and four times each second for the values.
        let rev = crate::rev();
        if rev == seen_rev && last_draw.elapsed() < Duration::from_millis(250) {
            continue;
        }
        seen_rev = rev;
        last_draw = Instant::now();
        let page = crate::current();
        let now = crate::page_now();
        for k in 0..drawn.len() {
            let (c, r) = (k % cols, k / cols);
            let key = if c < crate::COLS && r < crate::ROWS { page["keys"][r * crate::COLS + c].clone() } else { Value::Null };
            let lit = key.is_object() && now["keys"][r * crate::COLS + c]["lit"].as_bool().unwrap_or(false);
            let sig = format!("{}|{lit}", key["label"].as_str().unwrap_or(""));
            if drawn[k] == sig {
                continue;
            }
            drawn[k] = sig;
            let img = key_image(kind, key["label"].as_str().unwrap_or(""), key.is_object(), lit);
            if let Ok(data) = convert_image_with_format(kind.key_image_format(), DynamicImage::ImageRgb8(img)) {
                let _ = d.write_image(k as u8, &data);
            }
        }
        if let Some(img) = strip_image(kind, &page, &now) {
            let sig = format!("{:?}", img.as_raw().iter().step_by(97).collect::<Vec<_>>());
            if sig != strip {
                strip = sig;
                let (w, h) = img.dimensions();
                if matches!(kind, Kind::PlusXl) {
                    if let Ok(mut rect) = ImageRect::from_image(DynamicImage::ImageRgb8(img).rotate270()) {
                        rect.w = w as u16;
                        rect.h = h as u16;
                        let _ = d.write_lcd(0, 0, &rect);
                    }
                } else if let Ok(rect) = ImageRect::from_image(DynamicImage::ImageRgb8(img)) {
                    let _ = d.write_lcd(0, 0, &rect);
                }
            }
        }
        // Why: some unplugs give empty reads and no read error; the write to the device then fails, so it counts too.
        if let Err(e) = d.flush() {
            wbs_log::warn("streamdeck", &format!("the Stream Deck went away (write): {e}"));
            return fail(format!("the Stream Deck went away: {e}"));
        }
    }
}

/// Draws one key: its label in dot matrix, two lines of five characters, in the centre. An empty key is black.
///
/// Why: the device's keys look like the face's keys.
fn key_image(kind: Kind, label: &str, bound: bool, lit: bool) -> RgbImage {
    let n = kind.key_image_format().size.0 as u32;
    let mut img = RgbImage::from_pixel(n, n, Rgb([5, 6, 7]));
    if !bound {
        return img;
    }
    let (on, off) = if lit { GREEN } else { RED };
    let lines = crate::font::lines(&label.to_uppercase(), 5);
    let lines: Vec<String> = lines.into_iter().take(2).collect();
    // A dot pitch that fits five characters across the key (6 dots for each character).
    let dot = ((n as i32 - 8) / 30).max(1);
    let lh = 8 * dot;
    let y0 = (n as i32 - lh * lines.len() as i32) / 2;
    for (i, l) in lines.iter().enumerate() {
        let w = l.chars().count() as i32 * 6 * dot - dot;
        let x0 = (n as i32 - w) / 2;
        // First the unlit dots of the cells, then the lit dots (as the screens look).
        for ch in 0..l.chars().count() as i32 {
            for r in 0..7 {
                for b in 0..5 {
                    fill(&mut img, x0 + ch * 6 * dot + b * dot, y0 + i as i32 * lh + r * dot, dot, off);
                }
            }
        }
        crate::font::draw(l, x0, y0 + i as i32 * lh, dot, |x, y| put(&mut img, x, y, on));
    }
    if lit {
        // The glow: a green edge.
        for t in 0..2u32 {
            for x in 0..n {
                img.put_pixel(x, t, on);
                img.put_pixel(x, n - 1 - t, on);
                img.put_pixel(t, x, on);
                img.put_pixel(n - 1 - t, x, on);
            }
        }
    }
    img
}

/// Draws the strip of the + and the + XL: one part above each knob, its name (yellow) above its value (green).
///
/// Why: the knobs on the device show the same name and value as on the face. Other decks have no strip (None).
fn strip_image(kind: Kind, page: &Value, now: &Value) -> Option<RgbImage> {
    let (w, h) = match kind {
        Kind::Plus => (800u32, 100u32),
        Kind::PlusXl => (1200, 100),
        _ => return None,
    };
    let n = kind.encoder_count().max(1) as u32;
    let mut img = RgbImage::from_pixel(w, h, Rgb([5, 6, 7]));
    let piece = w / n;
    for k in 0..n as usize {
        let knob = &page["knobs"][k];
        if !knob.is_object() {
            continue;
        }
        let x0 = k as i32 * piece as i32 + 10;
        let name: String = knob["label"].as_str().unwrap_or("").to_uppercase().chars().take(12).collect();
        let v = &now["knobs"][k]["value"];
        let val = match v {
            Value::Number(x) => {
                let f = x.as_f64().unwrap_or(0.0);
                if f.abs() >= 100.0 { format!("{f:.0}") } else if f.abs() >= 10.0 { format!("{f:.1}") } else { format!("{f:.2}") }
            }
            Value::Bool(b) => if *b { "ON".into() } else { "OFF".into() },
            Value::Null => "--".into(),
            x => x.to_string().to_uppercase(),
        };
        let dot = 2;
        crate::font::draw(&name, x0, 14, dot, |x, y| put(&mut img, x, y, YELLOW.0));
        crate::font::draw(&val, x0, 54, 3, |x, y| put(&mut img, x, y, GREEN.0));
        // The line between the parts.
        if k > 0 {
            for y in 8..h - 8 {
                put(&mut img, k as i32 * piece as i32, y as i32, Rgb([40, 40, 40]));
            }
        }
    }
    Some(img)
}

/// Sets one pixel when it is in the image. Why: the font can draw past the edge.
fn put(img: &mut RgbImage, x: i32, y: i32, c: Rgb<u8>) {
    if x >= 0 && y >= 0 && (x as u32) < img.width() && (y as u32) < img.height() {
        img.put_pixel(x as u32, y as u32, c);
    }
}

/// Fills one dot (`dot - 1` pixels square). Why: the unlit dots of a key.
fn fill(img: &mut RgbImage, x: i32, y: i32, dot: i32, c: Rgb<u8>) {
    for dy in 0..(dot - 1).max(1) {
        for dx in 0..(dot - 1).max(1) {
            put(img, x + dx, y + dy, c);
        }
    }
}
