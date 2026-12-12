// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! STREAM DECK plugs in /api/streamdeck (its pages, the device) and /api/streamdeck/values (the page shown, polled).

use wbs_plugin::reply::loads_obj;
use wbs_plugin::{json_reply, Plugin, RouteResult};

struct StreamDeckPlugin;

impl Plugin for StreamDeckPlugin {
    wbs_plugin::endpoints!();
    fn name(&self) -> &'static str {
        "streamdeck"
    }
    fn devices(&self) -> Vec<wbs_plugin::Device> {
        let s = crate::status();
        vec![wbs_plugin::Device {
            id: "streamdeck".into(),
            label: "STREAM DECK".into(),
            kind: "control-surface".into(),
            on: s["device"]["found"].as_bool().unwrap_or(false),
            writes: vec![],
            reads: vec![],
            endpoints: vec!["/api/streamdeck".into()],
            extra: serde_json::json!({"page": s["page"], "pages": s["pages"].as_array().map_or(0, Vec::len), "device": s["device"]}),
        }]
    }
    fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
        match path {
            "/api/streamdeck" => Some(Ok(json_reply(&crate::status()))),
            "/api/streamdeck/values" => Some(Ok(json_reply(&crate::values()))),
            _ => None,
        }
    }
    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        (path == "/api/streamdeck").then(|| loads_obj(body).and_then(|d| crate::post(&d)).map(|v| json_reply(&v)))
    }
}

/// Plug STREAM DECK into the host.
pub fn plug() {
    wbs_plugin::register(&StreamDeckPlugin);
    wbs_plugin::params::declare(params());
    crate::start();
}

/// Its own parameters (IS-07, IS-12, the API card, LOGIC): the page shown.
pub fn params() -> Vec<wbs_plugin::params::Param> {
    use wbs_plugin::params::Param;
    vec![Param::number("streamdeck", "streamdeck/page", "STREAM DECK · PAGE", 0.0, (crate::MAX_PAGES - 1) as f64, "", 1.0)
        .read("/api/streamdeck", "/page")
        .write("/api/streamdeck", r#"{"page": $v}"#)]
}
