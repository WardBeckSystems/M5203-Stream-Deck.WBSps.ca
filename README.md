# STREAM DECK

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M5203 Stream Deck Keys and Pages

```mermaid
flowchart LR
    M5203__device(["USB STREAM DECK"])
    M5203__face(["XTM FACE"])
    M5203__pages[("PAGES")]
    M5203__action["KEY, KNOB ACTION"]
    M5203__registry[("PARAMETER REGISTRY")]
    M5203__values>"PAGE NOW"]
    M5203__screen(["KEY PICTURES"])
    M5203__poll(["FACE VALUES"])
    M5203__device --> M5203__action
    M5203__face --> M5203__action
    M5203__action --> M5203__registry
    M5203__registry --> M5203__values
    M5203__values --> M5203__screen
    M5203__values --> M5203__poll
    M5203__pages --> M5203__screen
    M5203__pages -.-> M5203__action
    M5203__face -.-> M5203__pages
    M5203__device -.-> M5203__pages
    M5203__pages -.-> M5203__values
```

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M5203 Stream Deck Keys** | KEYS AND KNOBS FOR ANY CONTROL | [#streamdeck](https://xtm.wbsps.ca/#streamdeck) | new module | [wbs-streamdeck](https://github.com/WardBeckSystems/M5203-Stream-Deck.WBSps.ca/tree/main/rust/src) |
| **M5203 Stream Deck Pages** | THE PAGES OF THE STREAM DECK | [#streamdeck](https://xtm.wbsps.ca/#streamdeck) | new module | [wbs-streamdeck](https://github.com/WardBeckSystems/M5203-Stream-Deck.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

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

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M5203 Stream Deck Keys

#### What it is for

The five M5203 key modules show one page of a Stream Deck: 36 keys and 6 knobs. Use them to work controls from many buckets in one place, with or without the USB device.

#### How it works

Each key and each knob is connected to a control of the Audio Tap. You make these connections with EDIT on the pages module. The page on the screen and the page on the USB device are the same, and the Tap works both. A key is green while its control is on.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Keys** | Work the control on their label. A LATCH key changes it at each push. A MOMENTARY key holds it on while you push. A TAP / HOLD key stays on after a short push, and is on only while you hold it after a long one; the SOLO, PFL and AFL keys of the first pages are such keys. An ACTION key starts it. A SET key gives it a fixed value. |
| 2 | **PFL, AFL and SOLO keys** | On the page PFL AFL. Work the listen keys of faders 1 to 8 on the PFL AFL page. |
| 3 | **SOLO CLEAR key** | On the page PFL AFL, in the narrow module; or on a key that you connect with EDIT. A key on faders/listen\_clear is always MOMENTARY. One push puts out every SOLO, PFL and AFL key. The key is lit while one of them is on. |
| 4 | **Knob screens** | Show the name of the control and its value now. NONE means that the knob is free. |
| 5 | **KNOB 1 to KNOB 6** | Change the value by one step for each detent. A click sets the start value of the control, when the page has one. |

#### How to open the microphone of a station

1. Go to the page with the talkback keys.
2. Push the key of the station.
3. Look at the colour of the key.

**Result:** The key is green while the microphone is open.

#### How to set a level with a knob

1. Read the names on the knob screens.
2. Drag the knob up for more, or down for less.
3. Read the new value on the screen.

**Result:** The control in the other bucket has the same value.

#### How to connect a key to a control

1. Push EDIT on the pages module.
2. Click the key.
3. Pick the module, then the control.
4. Pick LATCH, MOMENTARY or TAP / HOLD for a switch.
5. Write a label of 12 characters at most.
6. Push EDIT again.

**Result:** The key shows the label and works the control.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| A push on a key opens a list. | EDIT is on. | Push EDIT to finish. The keys then work again. |
| A key does nothing. | The key is empty, or its control does not run. | Look at its tooltip, and connect it again with EDIT. |
| A knob screen shows -- in place of a value. | The knob is free, or the Tap has no value for it. | Connect the knob with EDIT. |

#### Good to know

- The narrow module at the right has one column of keys and KNOB 5 and KNOB 6.

### M5203 Stream Deck Pages

#### What it is for

This module has the list of the pages and the keys to change them. It also sends the pages to a Stream Deck on the USB of this computer.

#### How it works

The Audio Tap keeps the pages. The green name is the page that you see. With EDIT on, a click on a key or a knob connects it to a control and does not work it. PUSH TO STREAM DECK starts the USB device with the same pages. The first pages are INTERCOM, CONSOLE and PFL AFL.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Page list** | Shows five pages. Click one to go to it. With EDIT on, a click on the green name lets you write a new one, 16 characters at most. |
| 2 | **Wheel** | Goes to the next or the previous page, one page for each detent. The ring of lamps shows the place in the list. |
| 3 | **EDIT** | Turns the connection mode on or off. |
| 4 | **NEW** | Adds a blank page after this page. |
| 5 | **DEL** | Deletes this page. It asks you first. The last page stays. |
| 6 | **DEVICE lamp** | Is green while the USB device runs the pages. It is red after an error, and the tooltip tells the reason. |
| 7 | **PUSH TO STREAM DECK** | Sends the pages to the USB device and starts it. |

#### How to make a page for a show

1. Push NEW.
2. Push EDIT.
3. Click the green name and write the name of the show.
4. Click each key that you need and pick its control.
5. Push EDIT again.

**Result:** The page is in the list, and its keys work.

#### How to use the pages on a Stream Deck

1. Connect the Stream Deck to the USB of the computer with the Tap.
2. Push PUSH TO STREAM DECK.
3. Look at the DEVICE lamp.

**Result:** The lamp is green, and the device shows the page.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The DEVICE lamp is red. | The Tap does not find the device or cannot open it. | Hold the pointer on the lamp and read the reason. On Linux, a udev rule must let the Tap open the device. |
| DEL is grey. | There is only one page. | Make another page with NEW first. |
| The keys do not work any more. | EDIT is still on. | Push EDIT. |
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M5203 Stream Deck Keys" height="420">
<img src="docs/front-m5203-pages.png" alt="The front of the M5203 Stream Deck Pages" height="420">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: STREAMDECK in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M5203 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#streamdeck](https://xtm.wbsps.ca/#streamdeck). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

The steps of each job are in the [Manual](#manual).
<!-- /made:use -->

## Controls

| Control | What it does |
|---|---|
| A key | Shows its label on a small dot-matrix screen. It is green with a glow while the control that it drives is on. LATCH changes the control at each press, MOMENTARY holds it on while pressed, ACTION fires it, SET sends a value. |
| A knob | A turn moves its number one step for each detent. A click sets it to its home. Its screen shows its name and value. |
| EDIT | When on, a click on a key or knob binds it, and does not press it: a module, then one of its parameters (the Tap's parameter registry, `GET /api/params`), then how it acts, then its label. A click on the page shown renames it. |
| NEW · DEL | Adds a blank page after this page · deletes this page (it asks first). |
| PUSH TO STREAM DECK | Sends the pages to the device. The lamp is green while the device runs them and red on an error. |

The first pages are INTERCOM (the stations' MIC and TALKBACK, OP / PROD TALK, SLATE, ALL OFF; the speakers and the
talkback level on the knobs), CONSOLE (faders ON / SOLO / M1 / M2, headphones; the fader levels on the knobs) and PFL
AFL (faders PFL / AFL / SOLO, with room to fill).

## Ins and outs

<!-- made:io -->
In: data only, no audio; out: data only, no audio.

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `streamdeck/page` is `GetStreamdeckPage` and `SetStreamdeckPage`; by OSC, the address `/streamdeck/page`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. The answers below are from a Tap with no settings, cut where "…" stands. Send a body with `curl -s localhost:8467/<route> -d '<body>'`.

**`GET /api/streamdeck`**

```json
{
  "page": 0,
  "pages": [{ "name": "INTERCOM", "keys": ["… 36 items"], "knobs": ["… 6 items"] }, "… 2 more"],
  "device": { "found": false, "pushed": false, "kind": "", "serial": "", "error": "" },
  "cols": 9,
  "rows": 4,
  "knobs": 6,
  "rev": 0,
  "device_driver": true
}
```

**`POST /api/streamdeck`**. The answer is the new state, as `GET` gives it.

```jsonc
{"page":0}
```

**`GET /api/streamdeck/values`**

```json
{
  "page": 0,
  "keys": [{ "value": true, "lit": true }, "… 35 more"],
  "knobs": [{ "value": 0 }, "… 5 more"]
}
```
<!-- /made:api -->

```
GET  /api/streamdeck          {page, pages: [{name, keys: [36 × key|null], knobs: [6 × knob|null]}], device, cols, rows, knobs, rev, device_driver}
GET  /api/streamdeck/values   {page, keys: [{value, lit}], knobs: [{value}]}
POST /api/streamdeck          {"pages": [...]} | {"page": 2} | {"press": {"key": 0, "down": true}} | {"turn": {"knob": 0, "by": 1}} | {"turn": {"knob": 0, "push": true}} | {"reset": true} | {"push": true}
```

| Field | Limits |
|---|---|
| `pages` | 1 … 64 pages. A page name has max. 16 characters. A key or knob label has max. 12 characters. |
| `pages[].keys[]` | `{label, path, mode, value?}`. `mode` is `latch`, `momentary`, `tap_or_hold`, `action` or `set`. `tap_or_hold`: a press under 300 ms leaves the key on, a longer one is on only while held; the default pages use it for SOLO, PFL and AFL. An older Tap reads it as `latch`. |
| `pages[].knobs[]` | `{label, path, scale?, home?}` |
| `press` | `key` 0 … 35. `down` is true when you do not give it. |
| `turn` | `knob` 0 … 5. `by` is the number of detents. `push: true` sets the home value. |
| `page` | A number. It wraps round at each end. |
| `reset` | `true` puts back the default pages. |
| `push` | `true` finds the device and drives it. |

Each `POST` gives the state, as `GET` does. A wrong key number, knob number or parameter path gives an error text.

- The Tap keeps the pages in `streamdeck.json` beside its log.
- The parameter `streamdeck/page` gives the page shown to IS-07, IS-12, the API card and LOGIC.
- PUSH TO STREAM DECK drives the device (feature `device`: elgato-streamdeck, MPL-2.0). On Linux, the build needs
  `libudev-dev`, and the Tap needs a udev rule for vendor `0fd9` to open the device.
- The keys show the XTM's 5 × 7 dot matrix. The strip shows the name and value of each knob. A swipe on the strip
  changes the page.

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `streamdeck/page` | STREAM DECK · PAGE | number | 0 … 63 | – | 1 | get, set |

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-streamdeck`](https://github.com/WardBeckSystems/M5203-Stream-Deck.WBSps.ca/tree/main/rust/src)

| Public item | What it does |
|---|---|
| `fn glyph(character: char) -> [u8; 7]` (`font`) | Gives the glyph of `character`: seven rows of five dots (bit 4 = the left dot). |
| `fn lines(text: &str, columns: usize) -> Vec<String>` (`font`) | Breaks words into lines of at most `columns` characters. |
| `fn draw(text: &str, left: i32, top: i32, dot: i32, mut pixel: impl FnMut(i32, i32))` (`font`) | Draws each lit dot of `text` at (`left`, `top`), with a dot pitch of `dot` pixels. |
| `fn default_pages() -> Vec<Value>` | Gives the default pages: INTERCOM, CONSOLE and PFL AFL (with room to fill). |
| `fn plug()` | Plugs STREAM DECK into the host, declares its parameter and reads the saved pages. |
| `fn start()` | Reads the saved pages into the state. |
| `const COLUMNS: usize = 9` | The columns of keys on the Stream Deck + XL. |
| `const ROWS: usize = 4` | The rows of keys on the Stream Deck + XL. |
| `const KEYS: usize = COLUMNS * ROWS` | The keys on a page (36). |
| `const KNOBS: usize = 6` | The knobs on a page. |
| `const MOST_PAGES: usize = 64` | The maximum number of pages kept. |
| `fn page_now() -> Value` | Gives the page shown with the values of its keys and knobs. |
| `fn status() -> Value` | GET /api/streamdeck: the pages, the page shown, the device and the shape of the deck. |
| `fn values() -> Value` | GET /api/streamdeck/values: the values that the face polls (a small reply: only the page shown). |
| `fn press(key_index: usize, down: bool) -> Result<(), String>` | A key pressed (down) or released: the bound control does its action. |
| `fn turn(knob_index: usize, by: f64, push: bool) -> Result<(), String>` | A knob turned by `by` detents (its step × scale each), or pushed (back to its home). |
| `fn go(page: i64)` | Shows page `page` (it wraps round at each end). |
| `fn post(body: &Map<String, Value>) -> Result<Value, String>` | Applies one POST /api/streamdeck. |

### Face

| Export | File | What it is |
|---|---|---|
| `const COLUMNS` | [web/deck.ts](web/deck.ts) | The deck's shape: 9 × 4 keys, 6 knobs. |
| `const fresh` | [web/deck.ts](web/deck.ts) | Makes the state without a Tap: one blank page. |
| `const deck` | [web/deck.ts](web/deck.ts) | The one deck state. |
| `class StreamDeckView` | [web/index.ts](web/index.ts) | The STREAM DECK bucket's view: it draws PAGES and the five deck modules and handles the clicks, the wheel and the knobs. |

`data-*` handles (the code looks for them): `data-cols`, `data-moved`, `data-sd`, `data-sd-key`, `data-sd-knob`, `data-sd-page`, `data-sd-screen`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-card`, `data-rack-units`, `data-title`, `data-v`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
The crate `wbs-streamdeck` is a member of the workspace of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), where this repo is `modules/Stream-Deck.WBSps.ca`. It builds there, not alone. Another crate of the workspace uses it with:

```toml
[dependencies]
wbs-streamdeck = { path = "../../Stream-Deck.WBSps.ca/rust" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! Uses the pages without a Tap and without a device: shows a page, and reads what each key is bound to.
//! Run it with `cargo run -p wbs-streamdeck --example use_it`.

use wbs_streamdeck::{go, status, KEYS};

fn main() {
    go(1); // The second page: CONSOLE.
    let deck = status();
    let page = &deck["pages"][1];
    assert_eq!((deck["page"].as_u64(), page["name"].as_str()), (Some(1), Some("CONSOLE")));
    for key_index in 0..KEYS {
        let key = &page["keys"][key_index];
        println!("key {key_index}: {} drives {} ({})", key["label"], key["path"], key["mode"]);
    }
}
```

Build and test:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
cargo test -p wbs-streamdeck
cargo run -p wbs-streamdeck --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a Tap plugin**: `wbs-streamdeck` plugs into the Audio Tap. Put it in the dependencies of `host/`; the host finds its `plug()`. Leave it out, and the Tap runs without it.
- **As a face**: the XTM mounts this repo as `Stream-Deck.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/app.ts`):

  ```ts
  mountLazy(streamdeckStageElement, () => import('../Stream-Deck.WBSps.ca/web'), (loaded, element) => new loaded.StreamDeckView(element).build());
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Stream-Deck.WBSps.ca
```
<!-- /made:test -->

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

## MIDI 2.0

The MIDI (Musical Instrument Digital Interface) 2.0 profile is a draft. It is not registered with the MIDI Association.
Read [midi/README.md](midi/README.md) and [midi/profile.json](midi/profile.json). The tool `tools/midi2_profiles.py`
(WBSps.ca) writes them. Do not edit them by hand.

Device `streamdeck`: bucket CONTROL (19), profile `7D 00 00 13 01`, parameter `streamdeck/page` (0 … 63).

## Install and deploy

1. Install the Ward-Beck Audio Tap on your computer. On Linux, get the download from the
   [Tap README](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap#-quick-start) and run `bash install.sh`.
2. Open the XTM (Ward-Beck XTM console) at https://xtm.wbsps.ca.
3. Open **CONTROL → STREAM DECK**.
4. To use a device, connect it by USB (Universal Serial Bus) and push **PUSH TO STREAM DECK**.

To install the Tap from source on Linux, do these steps. The default build of the Tap includes this plugin.

```sh
git clone --recursive https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
linux/install.sh
```

`linux/install.sh` installs the build package `libudev-dev` when it is missing. It also offers the udev rule
`/etc/udev/rules.d/70-ward-beck-streamdeck.rules`, so that the Tap can open the device.

For a developer: the XTM builds the face. In the XTM folder, run `npm install`, then `npm run dev` for a local page or
`npm run build` to write `dist/`. The maintainer deploys the site with `python3 deploy.py` from the XTM folder. This
repo has no deploy step of its own.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```

## Licence

Licensed under the Apache License 2.0 (see LICENSE and NOTICE). © 2016 Tony Kuzub, contributor and maintainer.
