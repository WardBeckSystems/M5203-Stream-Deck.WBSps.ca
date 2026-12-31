# Test: STREAM DECK

## Automated test

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

Run this command in the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca)):

```sh
node tools/module-test.mjs Stream-Deck.WBSps.ca
```

The command uses [test/module-test.json](test/module-test.json). It checks these items:

| Check | What it checks |
|---|---|
| `cargo test -p wbs-streamdeck` | The default pages (3 pages, 36 keys, 6 knobs). A page from the editor made complete. The pages wrap round. The font (words in lines, the dots of a character). |
| The XTM, headless, on CONTROL → STREAM DECK | Min. 6 modules, 36 `.sd-key`, 6 `.sd-knob` |
| `GET /api/streamdeck` (only when the Tap answers) | The keys `page`, `pages`, `device` |

These checks need no device.

## Test by hand

1. Open CONTROL → STREAM DECK. Make sure that PAGES and five modules show (four two keys wide, one a key wide), and
   that INTERCOM is green. Each module shows M5203 at the top right.
2. Turn the PAGES wheel. Make sure that CONSOLE shows, then PFL AFL, and that the keys follow.
3. Push EDIT, then click an empty key on PFL AFL. Pick a module, a switch, LATCH and a label. Push EDIT again to stop.
   Press the key. Make sure that it lights green and the control that it drives changes.
4. Turn a knob that is bound to a level. Make sure that its screen and the control follow. Click it. Make sure that
   it goes back to its home.
5. Connect a Stream Deck + XL on USB. Push PUSH TO STREAM DECK. Make sure that the lamp goes green and the keys show
   the page. Press a key on the device. Make sure that the screen follows.

## Test on the device (Stream Deck + XL)

Do these checks on a Stream Deck + XL ([#2](https://github.com/WardBeckSystems/M5203-Stream-Deck.WBSps.ca/issues/2)).
During the test, watch `curl localhost:8467/api/streamdeck` → `device.found` and `device.error`.
The code for each check is in `rust/src/deck.rs`.

| Check | What to see | If it is wrong |
|---|---|---|
| Key images | The dot-matrix labels are the correct size and upright. A lit key is green with its rim. | `key_image` |
| Knob direction and step | Turn a knob clockwise one detent. The on-screen knob turns clockwise by the same step. | The sign or scale of `by` at `EncoderTwist` |
| Strip | The six value screens are above their six knobs and upright. The + XL turns its strip image (`rotate270`). | `rotate90` in place of `rotate270` |
| Swipe | Swipe the strip right to left. The next page shows. | Swap the test `to.0 < from.0` at `TouchScreenSwipe` |
| Unplug and replug | Unplug: the lamp goes red. Replug and push PUSH: the lamp goes green and the page shows. | A read error or a failed write (`device.flush()`) ends the loop. When neither comes, add a `list_devices` check each 2 s in the loop |
| Smaller decks (5×3, 8×4) | The deck shows the top-left keys of the page. This is the wanted result. | `column < crate::COLUMNS && row < crate::ROWS` in the key loop |

Last test by hand: no record. Last test on the device: no record (no device was available on 2026-12-12).

## Test this repository alone

A clone of this repository is enough: the shared crates come from git.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
```
