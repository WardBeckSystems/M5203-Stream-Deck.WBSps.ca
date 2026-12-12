# Test: STREAM DECK

## Automated

From the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca)):

```sh
node tools/module-test.mjs Stream-Deck.WBSps.ca
```

It runs [test/module-test.json](test/module-test.json): `cargo test -p wbs-streamdeck` (pages cleaned, presses and
turns, the font), the XTM headless on CONTROL → STREAM DECK, and `GET /api/streamdeck` when the Tap answers.

## By hand

1. CONTROL → STREAM DECK: PAGES and five modules (four two keys wide, one a key wide), INTERCOM shown green.
2. Turn the PAGES wheel: CONSOLE, then PAGE 3; the keys follow.
3. EDIT, click an empty key on PAGE 3: pick a module, a switch, LATCH, a label. EDIT off; press it: it lights green and
   the control it drives flips.
4. A knob bound to a level: turn it, its screen and the control follow; click it, back home.
5. With a Stream Deck + XL on USB: PUSH TO STREAM DECK, the lamp goes green, the keys show the page; press one on the
   device and the screen follows.
