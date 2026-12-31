// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin for the Tap host: the routes /api/streamdeck (the pages, the device) and /api/streamdeck/values (the
//! page shown, polled), the devices list and the `streamdeck/page` parameter.
//!
//! Why a separate file: the host contract (wbs-plugin) stays apart from the rack's state. Used by: lib.rs (`plug`),
//! the host (it calls `wbs_streamdeck::plug`).

use wbs_plugin::reply::loads_object;
use wbs_plugin::{json_reply, Plugin, RouteResult};

/// The STREAM DECK plugin. Why: the host routes /api/streamdeck to it.
struct StreamDeckPlugin;

impl Plugin for StreamDeckPlugin {
    wbs_plugin::endpoints!();
    /// The plugin's name. Why: the host lists and logs plugins by name.
    fn name(&self) -> &'static str {
        "streamdeck"
    }
    /// One device: the control surface, on while a Stream Deck is found. Why: the devices list (Discovery, NMOS (Networked
    /// Media Open Specifications)) shows it.
    fn devices(&self) -> Vec<wbs_plugin::Device> {
        let status = crate::status();
        vec![wbs_plugin::Device {
            id: "streamdeck".into(),
            label: "STREAM DECK".into(),
            kind: "control-surface".into(),
            on: status["device"]["found"].as_bool().unwrap_or(false),
            writes: vec![],
            reads: vec![],
            endpoints: vec!["/api/streamdeck".into()],
            extra: serde_json::json!({"page": status["page"], "pages": status["pages"].as_array().map_or(0, Vec::len), "device": status["device"]}),
        }]
    }
    /// Answers GET /api/streamdeck and GET /api/streamdeck/values. Why: the face's polls.
    fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
        match path {
            "/api/streamdeck" => Some(Ok(json_reply(&crate::status()))),
            "/api/streamdeck/values" => Some(Ok(json_reply(&crate::values()))),
            _ => None,
        }
    }
    /// Answers POST /api/streamdeck. Why: the face, the editor and the API (Application Programming Interface) card change the rack here.
    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        (path == "/api/streamdeck").then(|| loads_object(body).and_then(|posted| crate::post(&posted)).map(|reply| json_reply(&reply)))
    }
}

/// Plugs STREAM DECK into the host, declares its parameter and reads the saved pages.
///
/// Why: the host calls it at the start.
pub fn plug() {
    wbs_plugin::register(&StreamDeckPlugin);
    wbs_plugin::params::declare(params());
    crate::start();
}

/// Gives the rack's own parameters: the page shown (`streamdeck/page`).
///
/// Why: IS-07, IS-12, the API card and LOGIC can then change the page.
pub fn params() -> Vec<wbs_plugin::params::Parameter> {
    use wbs_plugin::params::Parameter;
    vec![Parameter::number("streamdeck", "streamdeck/page", "STREAM DECK · PAGE", 0.0, (crate::MOST_PAGES - 1) as f64, "", 1.0)
        .read("/api/streamdeck", "/page")
        .write("/api/streamdeck", r#"{"page": $v}"#)]
}
