// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! PUSH TO STREAM DECK: the Tap drives the first Elgato Stream Deck on USB (Universal Serial Bus) (elgato-streamdeck,
//! MPL-2.0 (Mozilla Public License 2.0), as a library).
//!
//! - Each key draws its label in the XTM's (Ward-Beck XTM console) dot matrix: red, or green and lit while the control that it drives is on.
//! - The screen strip of the Plus and the Plus XL shows the name (yellow) and the value (green) of each knob.
//! - Keys, knobs and taps on the strip come back as presses and turns, the same as from the face (`crate::press`,
//!   `crate::turn`). A swipe on the strip changes the page.
//!
//! The device takes its keys row by row from the top left of the page's 9 × 4. A 5 × 3 deck shows the first five
//! columns and three rows. The + XL takes its strip as a 1200 × 100 region, with the picture turned 90° to the left
//! (as the `talktome` headless client found, Apache-2.0).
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
fn fail(error: impl std::fmt::Display) {
    // A deck that went away sends no release: let go of what it held.
    crate::release_all();
    crate::set_device(json!({"found": false, "pushed": false, "kind": "", "serial": "", "error": error.to_string()}));
}

/// Finds the device and runs it in a thread (only one thread: a second PUSH while it runs draws it again).
///
/// Why: POST `push` (PUSH TO STREAM DECK) calls it through `crate::push`.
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
    let human_interface = match new_hidapi() {
        Ok(opened) => opened,
        Err(error) => return fail(format!("USB HID: {error}")),
    };
    let Some((kind, serial)) = list_devices(&human_interface).into_iter().next() else {
        return fail("no Stream Deck on USB (Linux: the udev rule for vendor 0fd9 lets the Tap open it)");
    };
    let device = match StreamDeck::connect(&human_interface, kind, &serial) {
        #[allow(clippy::arc_with_non_send_sync)] // One thread only: get_reader() needs an Arc.
        Ok(connected) => Arc::new(connected),
        Err(error) => return fail(format!("{kind:?} {serial}: {error}")),
    };
    let _ = device.set_brightness(80);
    crate::set_device(json!({"found": true, "pushed": true, "kind": format!("{kind:?}"), "serial": serial, "error": ""}));
    wbs_log::information("streamdeck", &format!("driving the {kind:?} {serial}"));
    let reader = device.get_reader();
    let device_columns = kind.column_count().max(1) as usize;
    let mut drawn: Vec<String> = vec![String::new(); kind.key_count() as usize];
    let mut strip = String::new();
    let mut seen_revision = u64::MAX;
    let mut last_draw = Instant::now() - Duration::from_secs(1);
    loop {
        // The input: keys, knobs, the strip.
        match reader.read(Some(Duration::from_millis(50))) {
            Ok(updates) => {
                for update in updates {
                    match update {
                        DeviceStateUpdate::ButtonDown(button) | DeviceStateUpdate::ButtonUp(button) => {
                            let down = matches!(update, DeviceStateUpdate::ButtonDown(_));
                            let (column, row) = (button as usize % device_columns, button as usize / device_columns);
                            if column < crate::COLUMNS && row < crate::ROWS {
                                let _ = crate::press(row * crate::COLUMNS + column, down);
                            }
                        }
                        DeviceStateUpdate::EncoderTwist(encoder, by) if (encoder as usize) < crate::KNOBS => {
                            let _ = crate::turn(encoder as usize, by as f64, false);
                        }
                        DeviceStateUpdate::EncoderDown(encoder) if (encoder as usize) < crate::KNOBS => {
                            let _ = crate::turn(encoder as usize, 0.0, true);
                        }
                        DeviceStateUpdate::TouchScreenSwipe(from, to) => {
                            let page = crate::status()["page"].as_i64().unwrap_or(0);
                            crate::go(if to.0 < from.0 { page + 1 } else { page - 1 });
                        }
                        _ => {}
                    }
                }
            }
            Err(error) => {
                // Unplugged: report it. A new PUSH finds the device again.
                wbs_log::warn("streamdeck", &format!("the Stream Deck went away: {error}"));
                return fail(format!("the Stream Deck went away: {error}"));
            }
        }
        // Draw what changed: at each change, and four times each second for the values.
        let revision = crate::revision();
        if revision == seen_revision && last_draw.elapsed() < Duration::from_millis(250) {
            continue;
        }
        seen_revision = revision;
        last_draw = Instant::now();
        let page = crate::current();
        let now = crate::page_now();
        for button in 0..drawn.len() {
            let (column, row) = (button % device_columns, button / device_columns);
            let key = if column < crate::COLUMNS && row < crate::ROWS { page["keys"][row * crate::COLUMNS + column].clone() } else { Value::Null };
            let lit = key.is_object() && now["keys"][row * crate::COLUMNS + column]["lit"].as_bool().unwrap_or(false);
            let signature = format!("{}|{lit}", key["label"].as_str().unwrap_or(""));
            if drawn[button] == signature {
                continue;
            }
            drawn[button] = signature;
            let image = key_image(kind, key["label"].as_str().unwrap_or(""), key.is_object(), lit);
            if let Ok(data) = convert_image_with_format(kind.key_image_format(), DynamicImage::ImageRgb8(image)) {
                let _ = device.write_image(button as u8, &data);
            }
        }
        if let Some(image) = strip_image(kind, &page, &now) {
            let signature = format!("{:?}", image.as_raw().iter().step_by(97).collect::<Vec<_>>());
            if signature != strip {
                strip = signature;
                let (width, height) = image.dimensions();
                if matches!(kind, Kind::PlusXl) {
                    if let Ok(mut rectangle) = ImageRect::from_image(DynamicImage::ImageRgb8(image).rotate270()) {
                        rectangle.w = width as u16;
                        rectangle.h = height as u16;
                        let _ = device.write_lcd(0, 0, &rectangle);
                    }
                } else if let Ok(rectangle) = ImageRect::from_image(DynamicImage::ImageRgb8(image)) {
                    let _ = device.write_lcd(0, 0, &rectangle);
                }
            }
        }
        // Why: some unplugs give empty reads and no read error; the write to the device then fails, so it counts too.
        if let Err(error) = device.flush() {
            wbs_log::warn("streamdeck", &format!("the Stream Deck went away (write): {error}"));
            return fail(format!("the Stream Deck went away: {error}"));
        }
    }
}

/// Draws one key: its label in dot matrix, two lines of five characters, in the centre. An empty key is black.
///
/// Why: the device's keys look like the face's keys.
fn key_image(kind: Kind, label: &str, bound: bool, lit: bool) -> RgbImage {
    let side = kind.key_image_format().size.0 as u32;
    let mut image = RgbImage::from_pixel(side, side, Rgb([5, 6, 7]));
    if !bound {
        return image;
    }
    let (on, off) = if lit { GREEN } else { RED };
    let lines = crate::font::lines(&label.to_uppercase(), 5);
    let lines: Vec<String> = lines.into_iter().take(2).collect();
    // A dot pitch that fits five characters across the key (6 dots for each character).
    let dot = ((side as i32 - 8) / 30).max(1);
    let line_height = 8 * dot;
    let text_top = (side as i32 - line_height * lines.len() as i32) / 2;
    for (line_index, line) in lines.iter().enumerate() {
        let line_width = line.chars().count() as i32 * 6 * dot - dot;
        let line_left = (side as i32 - line_width) / 2;
        let line_top = text_top + line_index as i32 * line_height;
        // First the unlit dots of the cells, then the lit dots (as the screens look).
        for character_index in 0..line.chars().count() as i32 {
            for row in 0..7 {
                for bit in 0..5 {
                    fill(&mut image, line_left + character_index * 6 * dot + bit * dot, line_top + row * dot, dot, off);
                }
            }
        }
        crate::font::draw(line, line_left, line_top, dot, |horizontal, vertical| put(&mut image, horizontal, vertical, on));
    }
    if lit {
        // The glow: a green edge.
        for edge in 0..2u32 {
            for along in 0..side {
                image.put_pixel(along, edge, on);
                image.put_pixel(along, side - 1 - edge, on);
                image.put_pixel(edge, along, on);
                image.put_pixel(side - 1 - edge, along, on);
            }
        }
    }
    image
}

/// Draws the strip of the + and the + XL: one part above each knob, its name (yellow) above its value (green).
///
/// Why: the knobs on the device show the same name and value as on the face. Other decks have no strip (None).
fn strip_image(kind: Kind, page: &Value, now: &Value) -> Option<RgbImage> {
    let (width, height) = match kind {
        Kind::Plus => (800u32, 100u32),
        Kind::PlusXl => (1200, 100),
        _ => return None,
    };
    let encoder_count = kind.encoder_count().max(1) as u32;
    let mut image = RgbImage::from_pixel(width, height, Rgb([5, 6, 7]));
    let piece = width / encoder_count;
    for knob_index in 0..encoder_count as usize {
        let knob = &page["knobs"][knob_index];
        if !knob.is_object() {
            continue;
        }
        let piece_left = knob_index as i32 * piece as i32 + 10;
        let name: String = knob["label"].as_str().unwrap_or("").to_uppercase().chars().take(12).collect();
        let value = &now["knobs"][knob_index]["value"];
        let value_text = match value {
            Value::Number(number) => {
                let amount = number.as_f64().unwrap_or(0.0);
                if amount.abs() >= 100.0 { format!("{amount:.0}") } else if amount.abs() >= 10.0 { format!("{amount:.1}") } else { format!("{amount:.2}") }
            }
            Value::Bool(is_on) => if *is_on { "ON".into() } else { "OFF".into() },
            Value::Null => "--".into(),
            other => other.to_string().to_uppercase(),
        };
        let dot = 2;
        crate::font::draw(&name, piece_left, 14, dot, |horizontal, vertical| put(&mut image, horizontal, vertical, YELLOW.0));
        crate::font::draw(&value_text, piece_left, 54, 3, |horizontal, vertical| put(&mut image, horizontal, vertical, GREEN.0));
        // The line between the parts.
        if knob_index > 0 {
            for vertical in 8..height - 8 {
                put(&mut image, knob_index as i32 * piece as i32, vertical as i32, Rgb([40, 40, 40]));
            }
        }
    }
    Some(image)
}

/// Sets one pixel when it is in the image. Why: the font can draw past the edge.
fn put(image: &mut RgbImage, horizontal: i32, vertical: i32, colour: Rgb<u8>) {
    if horizontal >= 0 && vertical >= 0 && (horizontal as u32) < image.width() && (vertical as u32) < image.height() {
        image.put_pixel(horizontal as u32, vertical as u32, colour);
    }
}

/// Fills one dot (`dot - 1` pixels square). Why: the unlit dots of a key.
fn fill(image: &mut RgbImage, left: i32, top: i32, dot: i32, colour: Rgb<u8>) {
    for down in 0..(dot - 1).max(1) {
        for across in 0..(dot - 1).max(1) {
            put(image, left + across, top + down, colour);
        }
    }
}
