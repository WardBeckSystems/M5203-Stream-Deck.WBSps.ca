# STREAM DECK

STREAM DECK (model number **M5203**, on each of its faces) holds pages of keys and knobs. Each key and knob is bound to a control of the Ward-Beck Audio Tap.

- The XTM shows the pages under **CONTROL → STREAM DECK**.
- An Elgato Stream Deck + XL (9 × 4 keys, 6 knobs, a screen strip) on the Tap's computer shows the same pages.
- The Tap runs it (`/api/streamdeck`, crate `wbs-streamdeck`).
- The user asked for it (user, 2026-12-12: "under control, I would like a new rack called STREAM DECK", "make one of
  each and then make an editor … a bunch of pages with a scroll wheel like the presets in the logic", "there will need
  to be a PUSH TO STREAM DECK").

| Module | What it does |
|---|---|
| PAGES | The pages, five on each screen; the page shown is green. The wheel (one page for each detent). EDIT, NEW, DEL. PUSH TO STREAM DECK and its lamp. |
| Four modules two keys wide, one module one key wide | The page as the device has it: 9 columns × 4 rows of keys. Each module has a small screen and a knob below it (the narrow module has two: knobs 5 and 6). |

## Controls

| Control | What it does |
|---|---|
| A key | Shows its label on a small dot-matrix screen. It is green with a glow while the control that it drives is on. LATCH changes the control at each press, MOMENTARY holds it on while pressed, ACTION fires it, SET sends a value. |
| A knob | A turn moves its number one step for each detent. A click sets it to its home. Its screen shows its name and value. |
| EDIT | When on, a click on a key or knob binds it, and does not press it: a module, then one of its parameters (the Tap's parameter registry, `GET /api/params`), then how it acts, then its label. A click on the page shown renames it. |
| NEW · DEL | Adds a blank page after this page · deletes this page (it asks first). |
| PUSH TO STREAM DECK | Sends the pages to the device. The lamp is green while the device runs them and red on an error. |

The first pages are INTERCOM (the stations' MIC and TALKBACK, OP / PROD TALK, SLATE, ALL OFF; the speakers and the
talkback level on the knobs), CONSOLE (faders ON / SOLO / M1 / M2, headphones; the fader levels on the knobs) and a
blank page.

## API

```
GET  /api/streamdeck          {page, pages: [{name, keys: [36 × key|null], knobs: [6 × knob|null]}], device, cols, rows, knobs, rev, device_driver}
GET  /api/streamdeck/values   {page, keys: [{value, lit}], knobs: [{value}]}
POST /api/streamdeck          {"pages": [...]} | {"page": 2} | {"press": {"key": 0, "down": true}} | {"turn": {"knob": 0, "by": 1}} | {"turn": {"knob": 0, "push": true}} | {"reset": true} | {"push": true}
```

- The Tap keeps the pages in `streamdeck.json` beside its log.
- The parameter `streamdeck/page` gives the page shown to IS-07, IS-12, the API card and LOGIC.
- PUSH TO STREAM DECK drives the device (feature `device`: elgato-streamdeck, MPL-2.0). On Linux, the build needs
  `libudev-dev`, and the Tap needs a udev rule for vendor `0fd9` to open the device.
- The keys show the XTM's 5 × 7 dot matrix. The strip shows the name and value of each knob. A swipe on the strip
  changes the page.

## Files

| File | Job |
|---|---|
| `rust/src/lib.rs` | The state, the presses and turns, `GET`/`POST /api/streamdeck` |
| `rust/src/pages.rs` | The default pages and the clean-up of a page |
| `rust/src/store.rs` | The settings in `streamdeck.json` |
| `rust/src/deck.rs` | The USB device: input, keys and strip (feature `device`) |
| `rust/src/font.rs` | The 5 × 7 dot-matrix font for the device |
| `rust/src/plugin.rs` | The plugin for the Tap host: the routes, the device and the parameter |
| `rust/examples/use_it.rs` | The pages read in a program of its own, with no Tap and no device |
| `rust/build.rs` | Writes the plugin's endpoint catalogue |
| `web/index.ts` | The face: PAGES, the deck modules, the editor and the clicks |
| `web/deck.ts` | The face's state: the poll of `/api/streamdeck` and the `POST`s |
| `web/streamdeck.css` | The face's styles |
| `test/module-test.json` | The checks for `tools/module-test.mjs` (see [TEST.md](TEST.md)) |

The face imports the M475A wheel drawing through the XTM shell (`src/modules/wheel-art.ts`), not from
Monitor.WBSps.ca.

## Licence

Licensed under the Apache License 2.0 (see LICENSE and NOTICE). © 2016 Tony Kuzub, contributor and maintainer.
