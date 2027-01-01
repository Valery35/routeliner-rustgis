// SPDX-License-Identifier: GPL-3.0-or-later
//! 5.01 needs the working UTM CRS selected by the SDK as well as the metric features.
//! Use the SDK preparation and output conversion unchanged in both protocol modes.

use crate::product::Routeliner;
use rustgis_kit::{
    Call, Lang, Product,
    host::{Host, hello, parse_request},
    tool::{finish, prepare},
};
use serde_json::{Value as J, json};
use std::io::{BufRead, Write};

fn answer(p: &Routeliner, host: &mut dyn Call, req: &J, lang: Lang) -> J {
    if req["kind"] == "tool" && req["id"] == "check-routes" {
        let fc = &req["layers"][req["params"]["routes"].as_str().unwrap_or_default()];
        if fc.get("verticalCrs").is_some() || fc.get("crs").is_some()
            || fc["features"].as_array().is_some_and(|rows| rows.iter().any(|f| f.get("measures").is_some()))
        {
            return crate::dimensions::run(p, req, lang).unwrap_or_else(|reply| reply);
        }
    }
    let path = &req["params"]["rasters"];
    let second = req["params"]["second_raster"].as_str().filter(|s| !s.is_empty());
    if req["kind"] != "tool" || req["id"] != "profile-table"
        || ((path.is_null() || path == "") && second.is_none())
    {
        return rustgis_kit::runner::answer(p, host, req, lang);
    }
    let store = p.store();
    let mut prepared = match prepare(p.catalog(), p.options(), &store, req, lang) {
        Ok(v) => v,
        Err(reply) => return reply,
    };
    // RustGIS 0.13 передаёт один путь на каждое поле file.
    if let Some(extra) = second {
        let mut grids = match &prepared.values["RASTERS"] {
            J::Array(paths) => paths.clone(),
            J::Null => Vec::new(),
            J::String(path) if path.is_empty() => Vec::new(),
            path => vec![path.clone()],
        };
        grids.push(json!(extra));
        prepared.values["RASTERS"] = J::Array(grids);
    }
    prepared.values["@profile_epsg"] = json!(prepared.utm.epsg());
    match p.compute(prepared.tool, &prepared.values, lang) {
        Ok((outputs, messages)) => finish(&prepared, &outputs, messages, &store, lang).reply,
        Err(rustgis_kit::Failure::Run(e) | rustgis_kit::Failure::Values(e)) => json!({"error": e}),
    }
}

pub fn serve(p: &Routeliner, mut input: impl BufRead, output: impl Write) -> Result<(), String> {
    let mut first = String::new();
    if input.read_line(&mut first).map_err(|e| e.to_string())? == 0 {
        return Err("RustGIS: no request".into());
    }
    let mut host = Host::new(input, output);
    if let Some(default_lang) = hello(&first) {
        while let Some(message) = host.next_message() {
            if let Some(request) = message.get("command") {
                let mut request = request.clone();
                if request.get("lang").is_none() {
                    request["lang"] = json!(default_lang);
                }
                let mut reply = answer(p, &mut host, &request, Lang::of(request["lang"].as_str()));
                reply["id"] = message["id"].clone();
                host.send(&reply)?;
            } else if let Some(event) = message["event"].as_str() {
                p.event(&mut host, event);
            }
        }
        Ok(())
    } else {
        let reply = match parse_request(&first) {
            Ok(request) => answer(p, &mut host, &request, Lang::of(request["lang"].as_str())),
            Err(e) => json!({"error": e}),
        };
        host.send(&reply)
    }
}
