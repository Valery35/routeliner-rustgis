// SPDX-License-Identifier: GPL-3.0-or-later
//! Sample only the cells touched by the route. GDAL supplies CRS transformations and
//! block-cached GeoTIFF and GeoPackage access; interpolation follows Routeliner for QGIS.

use crate::core::profile::{interpolate, pixel_neighbors};
use serde_json::Value as J;
use std::{
    collections::HashMap,
    env,
    ffi::OsStr,
    fmt::Write as _,
    io::Write as _,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

struct Gdal {
    dir: PathBuf,
}

impl Gdal {
    fn locate() -> Result<Self, String> {
        let mut dirs = Vec::new();
        if let Some(dir) = env::var_os("ROUTELINER_GDAL_BIN") {
            dirs.push(PathBuf::from(dir));
        }
        if let Some(paths) = env::var_os("PATH") {
            dirs.extend(env::split_paths(&paths));
        }
        #[cfg(windows)]
        {
            if let Some(root) = env::var_os("OSGEO4W_ROOT") {
                dirs.push(PathBuf::from(root).join("bin"));
            }
            if let Some(programs) = env::var_os("ProgramFiles")
                && let Ok(entries) = std::fs::read_dir(programs)
            {
                let mut qgis: Vec<_> = entries
                    .flatten()
                    .filter(|e| e.file_name().to_string_lossy().starts_with("QGIS "))
                    .map(|e| e.path().join("bin"))
                    .collect();
                qgis.sort();
                dirs.extend(qgis.into_iter().rev());
            }
        }
        dirs.into_iter()
            .find(|dir| {
                ["gdalinfo", "gdaltransform", "gdallocationinfo"]
                    .iter()
                    .all(|n| executable(dir, n).is_file())
            })
            .map(|dir| Self { dir })
            .ok_or_else(|| {
                "Elevation raster: install GDAL utilities or set ROUTELINER_GDAL_BIN to their directory"
                    .into()
            })
    }

    fn run(&self, name: &str, args: &[&OsStr], input: String) -> Result<String, String> {
        let mut cmd = Command::new(executable(&self.dir, name));
        cmd.args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if let Some(root) = self.dir.parent() {
            let proj = root.join("share/proj");
            if proj.join("proj.db").is_file() {
                cmd.env("PROJ_DATA", proj);
            }
            let data = root.join("share/gdal");
            if data.is_dir() {
                cmd.env("GDAL_DATA", data);
            }
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x08000000);
        }
        let mut child = cmd.spawn().map_err(|e| format!("{name}: {e}"))?;
        let mut stdin = child.stdin.take().ok_or("Missing GDAL stdin")?;
        let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
        let output = child.wait_with_output().map_err(|e| e.to_string())?;
        let write_result = writer.join().map_err(|_| "GDAL input interrupted")?;
        if !output.status.success() {
            return Err(format!(
                "{name}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        write_result.map_err(|e| format!("{name}: {e}"))?;
        String::from_utf8(output.stdout).map_err(|e| format!("{name}: {e}"))
    }
}

fn executable(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}{}", env::consts::EXE_SUFFIX))
}

// GPKG image tiles can also be opened as rasters. Never use an RGB
// channel or a palette index as elevation. GDAL exposes 2D gridded
// coverages as a single numeric band, unlike byte imagery.
fn elevation_driver(info: &J) -> Result<(), String> {
    match info["driverShortName"].as_str() {
        Some("GTiff") => Ok(()),
        Some("GPKG") => {
            if info.pointer("/metadata/SUBDATASETS").is_some() {
                return Err("Select a GeoPackage with one elevation raster".into());
            }
            let bands = info["bands"]
                .as_array()
                .ok_or("Missing GeoPackage raster")?;
            if bands.len() != 1
                || !matches!(
                    bands[0]["type"].as_str(),
                    Some("Float32" | "UInt16" | "Int16")
                )
                || bands[0].get("colorTable").is_some()
            {
                return Err(
                    "A GeoPackage must contain a numeric elevation grid, not image tiles".into(),
                );
            }
            Ok(())
        }
        _ => Err("Select a GeoTIFF or GeoPackage elevation grid".into()),
    }
}

pub fn sample(
    path: &Path,
    epsg: u64,
    band: usize,
    points: &[(f64, f64)],
) -> Result<Vec<f64>, String> {
    let path = std::path::absolute(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let path = path.as_os_str();
    let gdal = Gdal::locate()?;
    let text = gdal.run("gdalinfo", &["-json".as_ref(), path], String::new())?;
    let info: J = serde_json::from_str(&text).map_err(|e| format!("gdalinfo: {e}"))?;
    elevation_driver(&info)?;
    if info
        .pointer("/coordinateSystem/wkt")
        .and_then(J::as_str)
        .is_none()
    {
        return Err("The elevation grid needs a defined CRS".into());
    }
    let dimension = |i: usize| {
        info["size"][i]
            .as_u64()
            .and_then(|v| usize::try_from(v).ok())
            .filter(|v| *v > 0)
            .ok_or("Invalid raster dimensions")
    };
    let (w, h) = (dimension(0)?, dimension(1)?);
    let meta = info["bands"]
        .as_array()
        .and_then(|b| band.checked_sub(1).and_then(|i| b.get(i)))
        .ok_or_else(|| format!("Band {band} is unavailable"))?;
    let nodata = meta["noDataValue"].as_f64();
    let float32 = meta["type"] == "Float32";
    let scale = meta["scale"].as_f64().unwrap_or(1.);
    let offset = meta["offset"].as_f64().unwrap_or(0.);
    if points.is_empty() {
        return Ok(Vec::new());
    }
    let mut input = String::new();
    for (x, y) in points {
        let _ = writeln!(input, "{x} {y}");
    }
    let source = format!("EPSG:{epsg}");
    let target = info
        .pointer("/stac/proj:epsg")
        .and_then(J::as_u64)
        .map(|code| format!("EPSG:{code}"));
    let mut args: Vec<&OsStr> = vec!["-i".as_ref(), "-t_srs".as_ref(), source.as_ref()];
    if let Some(ref target) = target {
        args.extend([OsStr::new("-s_srs"), target.as_ref()]);
    }
    args.push(path);
    let pixels = gdal.run("gdaltransform", &args, input)?;
    let mut windows = Vec::with_capacity(points.len());
    let mut indices = HashMap::new();
    let mut cells = String::new();
    for line in pixels.lines() {
        let mut xy = line.split_whitespace();
        let mut coord = || {
            xy.next()
                .and_then(|v| v.parse::<f64>().ok())
                .ok_or_else(|| format!("Invalid raster transformation: {line}"))
        };
        let window = pixel_neighbors(coord()?, coord()?, w, h);
        if let Some(window) = &window {
            for &(cell, _) in window {
                let next = indices.len();
                indices.entry(cell).or_insert_with(|| {
                    let _ = writeln!(cells, "{} {}", cell.0, cell.1);
                    next
                });
            }
        }
        windows.push(window);
    }
    if windows.len() != points.len() {
        return Err("GDAL returned an incomplete coordinate transformation".into());
    }
    if indices.is_empty() {
        return Ok(vec![f64::NAN; points.len()]);
    }
    let band = band.to_string();
    let values = gdal.run(
        "gdallocationinfo",
        &["-valonly".as_ref(), "-b".as_ref(), band.as_ref(), path],
        cells,
    )?;
    let values = sample_values(&values, indices.len())?;
    Ok(windows
        .into_iter()
        .map(|window| {
            interpolate(window, |cell| {
                let value = values[indices[&cell]];
                valid_sample(value, nodata, float32).then_some(value * scale + offset)
            })
        })
        .collect())
}

// gdalinfo and gdallocationinfo can print different decimal representations
// of one Float32 pixel. Do not mask adjacent samples or round Float64 grids.
fn valid_sample(value: f64, nodata: Option<f64>, float32: bool) -> bool {
    value.is_finite() && nodata.is_none_or(|n| {
        if float32 { value as f32 != n as f32 } else { value != n }
    })
}

/// GDAL versions differ on NoData: some print the band's sentinel, others
/// print a blank record. Keep one entry per requested pixel, including blanks.
fn sample_values(text: &str, expected: usize) -> Result<Vec<f64>, String> {
    let values = text
        .lines()
        .map(|line| {
            let value = line.trim();
            if value.is_empty() {
                return Ok(f64::NAN);
            }
            value
                .parse::<f64>()
                .map_err(|e| format!("Invalid raster value '{value}': {e}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if values.len() != expected {
        return Err("GDAL returned an incomplete raster sample".into());
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::{sample_values, valid_sample};

    #[test]
    fn decimal_nodata_respects_band_precision() {
        let marker = Some(-9999.9);
        let value = -9999.9_f32;
        assert!(!valid_sample(f64::from(value), marker, true));
        assert!(valid_sample(f64::from(value.next_up()), marker, true));
        assert!(valid_sample(f64::from(value), marker, false));
        assert!(!valid_sample(f64::NAN, None, false));
    }

    #[test]
    fn blank_gdal_records_keep_their_pixel_positions() -> Result<(), String> {
        let v = sample_values("\r\n82.5\r\n-9999\r\n\r\n", 4)?;
        assert!(v[0].is_nan() && v[3].is_nan());
        assert_eq!(&v[1..3], &[82.5, -9999.0]);
        assert!(sample_values("1\n", 2).is_err());
        assert!(sample_values("invalid\n", 1).is_err());
        Ok(())
    }
}

#[cfg(test)]
mod coverage_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn coverage_not_imagery() {
        let mut info = json!({"driverShortName":"GPKG","bands":[{"type":"Float32"}]});
        assert!(elevation_driver(&info).is_ok());
        info["bands"][0]["type"] = json!("Byte");
        assert!(elevation_driver(&info).is_err());
        info["bands"] = json!([{"type":"UInt16"},{"type":"UInt16"}]);
        assert!(elevation_driver(&info).is_err());
        info["bands"] = json!([{"type":"Int16"}]);
        info["metadata"] = json!({"SUBDATASETS":{"SUBDATASET_1_NAME":"test"}});
        assert!(elevation_driver(&info).is_err());
    }

    #[test]
    #[ignore = "set TEST_DEM_TIF and TEST_DEM_GPKG to matching EPSG:32640 quarry rasters"]
    fn same_route() -> Result<(), String> {
        let path = |key| {
            env::var_os(key)
                .map(PathBuf::from)
                .ok_or("Missing test raster")
        };
        let points: Vec<_> = (0..=300)
            .map(|i| (496800. + i as f64 * 10., 6595000.))
            .collect();
        let a = sample(&path("TEST_DEM_TIF")?, 32640, 1, &points)?;
        let b = sample(&path("TEST_DEM_GPKG")?, 32640, 1, &points)?;
        assert_eq!(a.len(), points.len());
        assert_eq!(b.len(), a.len());
        let valid = a.iter().filter(|v| v.is_finite()).count();
        eprintln!("{} valid, {} outside", valid, points.len() - valid);
        assert!(valid > 100 && valid < points.len());
        for (x, y) in a.iter().zip(b) {
            assert!(
                (x.is_nan() && y.is_nan()) || (x - y).abs() < 0.0001,
                "{x} vs {y}"
            );
        }
        Ok(())
    }
}
