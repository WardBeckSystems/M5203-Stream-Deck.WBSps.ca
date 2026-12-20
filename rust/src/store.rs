// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The settings file: the pages and the page shown, in streamdeck.json beside the Tap's log.
//!
//! Why a separate file: the file input and output is one job. lib.rs holds the state and the actions.
//!
//! Used by: lib.rs (`save` after each change of the pages, `start` from plugin.rs).

use crate::pages::clean_page;
use crate::{lock, rack_state, MOST_PAGES};
use serde_json::{json, Value};
use std::path::PathBuf;

/// Gives the path of streamdeck.json (beside the log). Why: `save` and `start` use the same file.
fn file() -> PathBuf {
    wbs_log::log_path().with_file_name("streamdeck.json")
}

/// Writes the pages and the page shown to streamdeck.json.
///
/// Why: the pages must stay after a restart of the Tap. An error goes to the log; the state does not change.
pub(crate) fn save() {
    let saved = { let state = lock(rack_state()); json!({"page": state.page, "pages": state.pages}) };
    // Write the whole file, then rename it over the old file. Thus a crash never leaves half a file.
    let temporary = file().with_extension("json.new");
    let written = std::fs::write(&temporary, serde_json::to_string_pretty(&saved).unwrap_or_default()).and_then(|_| std::fs::rename(&temporary, file()));
    if let Err(error) = written {
        wbs_log::warn("streamdeck", &format!("could not save {}: {error}", file().display()));
    }
}

/// Reads the saved pages into the state. Without a file, the state keeps the default pages (one of each).
///
/// Why: plugin.rs calls it when the Tap plugs the module in, so that the pages of the last run come back.
pub fn start() {
    let Some(saved) = std::fs::read_to_string(file()).ok().and_then(|text| serde_json::from_str::<Value>(&text).ok()) else { return };
    let Some(saved_pages) = saved["pages"].as_array().filter(|pages| !pages.is_empty()) else { return };
    let mut state = lock(rack_state());
    state.pages = saved_pages.iter().take(MOST_PAGES).enumerate().map(|(page_index, page)| clean_page(page, page_index)).collect();
    state.page = (saved["page"].as_u64().unwrap_or(0) as usize).min(state.pages.len() - 1);
}
