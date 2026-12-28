# Block diagrams: Stream-Deck.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M5203 Stream Deck Keys and Pages

Read from: [rust/src/lib.rs](rust/src/lib.rs), [rust/src/plugin.rs](rust/src/plugin.rs), [rust/src/pages.rs](rust/src/pages.rs), [rust/src/store.rs](rust/src/store.rs), [rust/src/deck.rs](rust/src/deck.rs), [rust/src/font.rs](rust/src/font.rs), [web/deck.ts](web/deck.ts)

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

| Block | Role | What it does | Parameters |
|---|---|---|---|
| USB STREAM DECK | input | First deck found on PUSH (feature `device`): keys, knobs, strip swipes; read every 50 ms | – |
| XTM FACE | input | POST /api/streamdeck press, turn, page, pages, push, reset | – |
| PAGES | store | At most 64 pages of 36 keys and 6 knobs, saved in streamdeck.json | `streamdeck/page` |
| KEY, KNOB ACTION | processor | Latch, momentary, fire or set a value; a knob adds step × scale, push goes home | – |
| PARAMETER REGISTRY | store | The bound parameters | – |
| PAGE NOW | detector | Value and lit state of each bound key and knob | – |
| KEY PICTURES | output | Dot-matrix keys and knob strip, at each change and every 250 ms | – |
| FACE VALUES | output | GET /api/streamdeck/values, four times a second | – |
