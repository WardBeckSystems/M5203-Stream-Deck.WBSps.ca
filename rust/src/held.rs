// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The held keys of the deck: `momentary` (on while held) and `tap_or_hold` (a tap latches, a hold is momentary).
//!
//! The rule of `tap_or_hold` is the console's one rule for listen keys (XTM (Ward-Beck XTM console) issue 405; on the
//! page: src/core/tap-or-hold.ts of the XTM):
//!
//! - a dark key goes on when it goes down;
//! - let go before `TAP_LIMIT`, it stays on; let go later, it goes off;
//! - a lit key goes off when it is let go, after any time;
//! - a deck that is unplugged lets go of its keys: a held key goes off, a key latched before its press stays on.
//!
//! Each press notes the path, the time and the lamp at key down. The release reads that note, so a page change during
//! a hold cannot release another key.
//!
//! Why a separate file: the rule is pure (no state, no clock of its own), so the tests give it the times.

use std::time::{Duration, Instant};

/// The border between a tap and a hold. The same 300 milliseconds as on the page.
pub(crate) const TAP_LIMIT: Duration = Duration::from_millis(300);

/// How a held key acts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Manner {
    /// On while held.
    Momentary,
    /// A tap latches, a hold is momentary.
    TapOrHold,
}

impl Manner {
    /// Gives the manner of a key `mode`, or None for a mode that is not held (latch, action, set).
    pub(crate) fn of(mode: &str) -> Option<Manner> {
        match mode {
            "momentary" => Some(Manner::Momentary),
            "tap_or_hold" => Some(Manner::TapOrHold),
            _ => None,
        }
    }

    /// Tells if the press itself sends "on": always for a momentary key, for a tap-or-hold key only when it is dark.
    pub(crate) fn turns_on_at_press(self, was_lit: bool) -> bool {
        self == Manner::Momentary || !was_lit
    }
}

/// What a press noted at key down.
#[derive(Clone, Debug)]
pub(crate) struct Held {
    /// The parameter of the key that went down.
    pub path: String,
    pub manner: Manner,
    /// The lamp at key down.
    pub was_lit: bool,
    /// When the key went down.
    pub at: Instant,
}

impl Held {
    /// Tells if the release at `now` sends "off".
    pub(crate) fn at_release(&self, now: Instant) -> bool {
        match self.manner {
            Manner::Momentary => true,
            Manner::TapOrHold => self.was_lit || now.saturating_duration_since(self.at) >= TAP_LIMIT,
        }
    }

    /// Tells if a press that ends with no release (the deck went away) sends "off": a key latched before stays on.
    pub(crate) fn at_cancel(&self) -> bool {
        self.manner == Manner::Momentary || !self.was_lit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(manner: Manner, was_lit: bool, at: Instant) -> Held {
        Held { path: "faders/3/pfl".into(), manner, was_lit, at }
    }

    #[test]
    fn a_tap_latches_and_a_hold_is_momentary() {
        let down = Instant::now();
        let dark = held(Manner::TapOrHold, false, down);
        assert!(Manner::TapOrHold.turns_on_at_press(false), "a dark key goes on at the press");
        assert!(!dark.at_release(down + Duration::from_millis(299)), "a tap stays on");
        assert!(dark.at_release(down + Duration::from_millis(301)), "a hold goes off");
        assert!(dark.at_release(down + TAP_LIMIT), "the limit itself is a hold");
    }

    #[test]
    fn a_lit_key_goes_off_at_the_release_after_any_time() {
        let down = Instant::now();
        let lit = held(Manner::TapOrHold, true, down);
        assert!(!Manner::TapOrHold.turns_on_at_press(true), "nothing at the press: it is on already");
        assert!(lit.at_release(down + Duration::from_millis(20)) && lit.at_release(down + Duration::from_secs(5)));
    }

    #[test]
    fn a_momentary_key_is_on_only_while_held() {
        let down = Instant::now();
        for was_lit in [false, true] {
            assert!(Manner::Momentary.turns_on_at_press(was_lit));
            assert!(held(Manner::Momentary, was_lit, down).at_release(down + Duration::from_millis(10)));
            assert!(held(Manner::Momentary, was_lit, down).at_cancel());
        }
    }

    #[test]
    fn an_unplugged_deck_releases_a_held_key_and_leaves_a_latched_key() {
        let down = Instant::now();
        assert!(held(Manner::TapOrHold, false, down).at_cancel(), "held: off");
        assert!(!held(Manner::TapOrHold, true, down).at_cancel(), "latched before the press: it stays on");
    }

    #[test]
    fn the_modes() {
        assert_eq!((Manner::of("momentary"), Manner::of("tap_or_hold")), (Some(Manner::Momentary), Some(Manner::TapOrHold)));
        assert_eq!((Manner::of("latch"), Manner::of("action"), Manner::of("set")), (None, None, None));
    }
}
