# STREAM DECK

Pages of keys and knobs bound to any control of the Ward-Beck Audio Tap, on screen in the XTM (CONTROL → STREAM DECK)
and on an Elgato Stream Deck + XL (9 × 4 keys, 6 knobs, a screen strip) plugged into the computer the Tap runs on.

| Module | What |
|---|---|
| PAGES | the pages, five a screen, the one shown green; the wheel (a page a detent); EDIT, NEW, DEL; PUSH TO STREAM DECK and its lamp |
| four modules two keys wide, one a key wide | the page as the device has it: 9 columns × 4 rows of keys, a little screen and a knob under each module (the narrow one two: knobs 5 and 6) |

* A key: its label on a little dot-matrix screen; green and glowing while what it drives is on. LATCH flips it,
  MOMENTARY holds it while pressed, ACTION fires it, SET sends a value.
* A knob: turned, its number moves a step a detent; clicked, back to its home. Its screen: name and value.
* EDIT: a key or knob clicked is bound instead of pressed: a module, then one of its parameters (the Tap's parameter
  registry, `GET /api/params`), then how it acts, then its label. A page clicked is renamed.
* The pages start with INTERCOM (stations' MIC and TALKBACK, OP / PROD TALK, SLATE, ALL OFF; speakers and talkback
  level on the knobs), CONSOLE (faders ON / SOLO / M1 / M2, headphones; fader levels on the knobs) and a blank page.

## The Tap side (rust/, crate `wbs-streamdeck`)

* `GET /api/streamdeck` — the pages, the page shown, the device. `GET /api/streamdeck/values` — the page shown, each
  key lit or not, each knob's value. `POST /api/streamdeck` with `{pages}`, `{page}`, `{press:{key,down}}`,
  `{turn:{knob,by|push}}`, `{reset:true}` or `{push:true}`.
* Saved in `streamdeck.json` beside the log.
* PUSH TO STREAM DECK drives the device (feature `device`: elgato-streamdeck, MPL-2.0; on Linux it needs `libudev-dev`
  to build and a udev rule for vendor `0fd9` to open the device). Keys are drawn in the XTM's 5 × 7 dot matrix; the
  strip shows each knob's name and value; a swipe on it turns the page.

## Licence

Apache 2.0 (LICENSE, NOTICE). © 2016 Tony Kuzub, contributor and maintainer.
