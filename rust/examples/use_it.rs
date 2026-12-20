// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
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
