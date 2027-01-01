// SPDX-License-Identifier: GPL-3.0-or-later
//! Tool 1.02. Measures follow vertices through sorting and reversal.
use crate::product::Routeliner;
use rustgis_kit::{
    Lang, Product,
    geom::Frame,
    tool::{finish, prepare},
};
use serde_json::{Value as J, json};

// RustGIS gp.run sends degrees without a CRS. A host.features request in
// layer coordinates can instead carry a named WGS84 UTM zone in metres.
fn native_utm(fc: &J) -> Result<Option<rustgis_kit::geo::Utm>, J> {
    let Some(name) = fc["crs"]["properties"]["name"].as_str() else {
        return Ok(None);
    };
    if name == "EPSG:4326" || name == "OGC:CRS84" {
        return Ok(None);
    }
    let code = name
        .strip_prefix("EPSG:")
        .and_then(|s| s.parse::<u32>().ok());
    match code {
        Some(n @ (32601..=32660 | 32701..=32760)) => Ok(Some(rustgis_kit::geo::Utm {
            zone: (n % 100) as u8,
            north: n < 32700,
        })),
        _ => Err(
            json!({"error":format!("Unsupported layer CRS {name}. Supply WGS84 degrees or WGS84 UTM.")}),
        ),
    }
}

pub(crate) fn run(p: &Routeliner, req: &J, lang: Lang) -> Result<J, J> {
    let store = p.store();
    let mut job = prepare(p.catalog(), p.options(), &store, req, lang)?;
    let fc = &req["layers"][req["params"]["routes"].as_str().unwrap_or_default()];
    if fc["crs"]["properties"]["name"] == "ENGINEERING" {
        return Err(json!({"error":"1.02: ENGINEERING needs a local metric frame."}));
    }
    let native = native_utm(fc)?;
    if let Some(zone) = native {
        job.utm = zone;
    }
    let input = fc["features"].as_array().ok_or_else(invalid)?;
    let vc = &fc["verticalCrs"];
    let factor = vc["unitToMetre"].as_f64().unwrap_or(1.);
    let routes = job.values["ROUTES"].as_array_mut().ok_or_else(invalid)?;
    if routes.len() != input.len() {
        return Err(invalid());
    }
    for (src, dst) in input.iter().zip(routes) {
        let mut i = 0;
        let measures = src.get("measures");
        let parts = dst["parts"].as_array_mut().ok_or_else(invalid)?;
        let coords = &src["geometry"]["coordinates"];
        for (part_index, part) in parts.iter_mut().enumerate() {
            let raw = match src["geometry"]["type"].as_str() {
                Some("LineString") => coords,
                Some("MultiLineString") => &coords[part_index],
                _ => return Err(invalid()),
            };
            let points = part.as_array_mut().ok_or_else(invalid)?;
            if native.is_some() && raw.as_array().map(Vec::len) != Some(points.len()) {
                return Err(invalid());
            }
            for (index, point) in points.iter_mut().enumerate() {
                if native.is_some() {
                    for axis in 0..2 {
                        point[axis] = json!(raw[index][axis].as_f64().ok_or_else(invalid)?);
                    }
                }
                if let Some(z) = point[2].as_f64() {
                    point[2] = json!(z * factor);
                }
                if let Some(ms) = measures {
                    let m = ms
                        .get(i)
                        .filter(|x| x.is_null() || x.is_number())
                        .ok_or_else(invalid)?;
                    point.as_array_mut().ok_or_else(invalid)?.push(m.clone());
                }
                i += 1;
            }
        }
        if let Some(ms) = measures
            && ms.as_array().map(Vec::len) != Some(i)
        {
            return Err(invalid());
        }
    }
    job.values["@route_dimensions"] = json!(true);
    job.frame = Frame::Native(format!("EPSG:{}", job.utm.epsg()));
    let (out, messages) = p
        .compute(job.tool, &job.values, lang)
        .map_err(|e| match e {
            rustgis_kit::Failure::Run(s) | rustgis_kit::Failure::Values(s) => json!({"error":s}),
        })?;
    let mut reply = finish(&job, &out, messages, &store, lang).reply;
    let fc = &mut reply["ok"]["layers"][0]["geojson"];
    let mut has_z = false;
    let features = fc["features"].as_array_mut().ok_or_else(invalid)?;
    let raw = out["OUTPUT"]["features"].as_array().ok_or_else(invalid)?;
    if features.len() != raw.len() {
        return Err(invalid());
    }
    for (f, r) in features.iter_mut().zip(raw) {
        let mut parts = r["axes"].clone();
        let mut xy = 0.;
        let mut xyz = Some(0.);
        for part in parts.as_array_mut().ok_or_else(invalid)? {
            let points = part.as_array_mut().ok_or_else(invalid)?;
            for pair in points.windows(2) {
                let delta = |k: usize| Some(pair[1][k].as_f64()? - pair[0][k].as_f64()?);
                let d = delta(0)
                    .ok_or_else(invalid)?
                    .hypot(delta(1).ok_or_else(invalid)?);
                xy += d;
                xyz = xyz.zip(delta(2)).map(|(a, dz)| a + d.hypot(dz));
            }
            for point in points {
                if let Some(z) = point[2].as_f64() {
                    point[2] = json!(z / factor);
                    has_z = true;
                } else {
                    point.as_array_mut().ok_or_else(invalid)?.truncate(2);
                }
            }
        }
        let props = &mut f["properties"];
        props["rl_xy"] = json!(xy);
        props["rl_xyz"] = json!(xyz);
        if let Some(ms) = r["ms"].as_array() {
            let flat: Vec<_> = ms.iter().filter_map(J::as_array).flatten().collect();
            props["rl_m_from"] = json!(flat.first());
            props["rl_m_to"] = json!(flat.last());
            props["rl_m_delta"] = json!(
                flat.last()
                    .and_then(|b| Some(b.as_f64()? - flat.first()?.as_f64()?))
            );
            f["measures"] = json!(flat);
        }
        f["geometry"] = if parts.as_array().is_some_and(|v| v.len() == 1) {
            json!({"type":"LineString","coordinates":parts[0]})
        } else {
            json!({"type":"MultiLineString","coordinates":parts})
        };
    }
    if has_z {
        fc["verticalCrs"] = vc.clone();
    }
    Ok(reply)
}
fn invalid() -> J {
    json!({"error":"1.02: invalid route geometry or measure count"})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_utm_input_is_not_longitude_latitude() {
        let p = Routeliner::new().unwrap();
        let req = json!({"kind":"tool","id":"check-routes",
            "params":{"routes":"r","route_id":"rid","reverse":false,"use_z":true,"snap":0.01},
            "layers":{"r":{"type":"FeatureCollection","crs":{"type":"name","properties":{"name":"EPSG:32637"}},
            "features":[{"type":"Feature","properties":{"rid":"A"},"measures":[1200,1215],
            "geometry":{"type":"LineString","coordinates":[[500000,6200000,0],[500010,6200000,105]]}}]}}});
        let reply = run(&p, &req, Lang::En).unwrap();
        let layer = &reply["ok"]["layers"][0]["geojson"];
        assert_eq!(layer["crs"]["properties"]["name"], "EPSG:32637");
        let f = &layer["features"][0];
        assert_eq!(f["properties"]["rl_xy"], 10.0);
        assert_eq!(f["geometry"]["coordinates"][0][0], 500000.0);
    }

    #[test]
    fn check_dimensions_follow_vertices() {
        let p = Routeliner::new().unwrap();
        let mut req = json!({"kind":"tool","id":"check-routes",
            "params":{"routes":"r","route_id":"rid","reverse":true,"use_z":true,"snap":0.01},
            "layers":{"r":{"type":"FeatureCollection","verticalCrs":{"code":"EPSG:5773","unitToMetre":1,"direction":"up"},
            "features":[{"type":"Feature","properties":{"rid":"A"},
            "geometry":{"type":"LineString","coordinates":[[39.0,56.0,0],[39.001,56.0,105]]},"measures":[1200,1215]}]}}});
        let reply = run(&p, &req, Lang::En).unwrap();
        let layer = &reply["ok"]["layers"][0]["geojson"];
        assert_eq!(layer["verticalCrs"]["code"], "EPSG:5773");
        let f = &layer["features"][0];
        assert_eq!(f["measures"], json!([1215.0, 1200.0]));
        assert_eq!(f["geometry"]["coordinates"][1][2], 0.);
        let a = &f["properties"];
        assert_eq!(a["rl_m_delta"], -15.);
        assert!(
            (a["rl_xy"].as_f64().unwrap().hypot(105.) - a["rl_xyz"].as_f64().unwrap()).abs() < 1e-6
        );
        req["layers"]["r"]["features"][0]["measures"] = json!([0]);
        assert!(run(&p, &req, Lang::En).is_err());
    }
}
