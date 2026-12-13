# Test: STREAM DECK

## Automated test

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
   that INTERCOM is green.
2. Turn the PAGES wheel. Make sure that CONSOLE shows, then PAGE 3, and that the keys follow.
3. Push EDIT, then click an empty key on PAGE 3. Pick a module, a switch, LATCH and a label. Push EDIT again to stop.
   Press the key. Make sure that it lights green and the control that it drives changes.
4. Turn a knob that is bound to a level. Make sure that its screen and the control follow. Click it. Make sure that
   it goes back to its home.
5. Connect a Stream Deck + XL on USB. Push PUSH TO STREAM DECK. Make sure that the lamp goes green and the keys show
   the page. Press a key on the device. Make sure that the screen follows.

Last test by hand: no record.
