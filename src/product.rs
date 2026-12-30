// Routeliner для RustGIS - события на маршрутах и пикетаж.
// Copyright (C) 2026 ООО «Информ++». Лицензия GPL 3.0 или новее.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Routeliner как продукт крейта `rustgis-kit`: что у расширения своё.
//!
//! Протокол RustGIS, окно инструмента по `tools.json`, перевод градусов
//! в метры зоны UTM и обратно, итоги слоями и таблицами, упаковка - в
//! крейте. Здесь расчёт инструментов ([`crate::tools`]) и команда «О
//! расширении».

use rustgis_kit::runner::no_command;
use rustgis_kit::{Call, Catalog, Failure, Lang, Options, Product, Store, Tool};
use serde_json::{Value as J, json};

/// Описания инструментов - выгрузка модуля QGIS (`fixtures/tools.json`
/// модуля, собирает `tools/export_tools.py`).
pub const TOOLS_JSON: &str = include_str!("../fixtures/tools.json");

/// Инструменты Routeliner в RustGIS, в порядке панели.
pub const OPTIONS: Options = Options {
    toolbox: "Routeliner",
    offered: crate::tools::DONE,
    xy_tables: &[],
};

/// Страница модуля.
pub const HOME: &str = "https://github.com/Valery35/routeliner";

pub struct Routeliner {
    pub catalog: Catalog,
    /// Привязки динамических слоёв сессии (3.01, 3.02).
    pub live: crate::live::Live,
}

impl Routeliner {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            catalog: Catalog::parse(TOOLS_JSON)?,
            live: crate::live::Live::default(),
        })
    }

    /// Динамический инструмент по id команды RustGIS.
    fn live_of(&self, id: &str) -> Option<&'static str> {
        crate::live::LIVE
            .iter()
            .map(|(l, _)| *l)
            .find(|l| self.catalog.tool(l).is_some_and(|t| t.rg_id() == id))
    }
}

/// «О расширении» на языке показа.
fn about(lang: Lang, section: Option<&str>) -> J {
    let (text, links) = match lang {
        Lang::Ru => (
            vec![
                "События на маршрутах и пикетаж для RustGIS. Инструменты считают так же, как модуль QGIS Routeliner, номера инструментов и поля rl_* те же.",
                "Разработано при поддержке ООО «Информ++» (www.informpp.ru).",
            ],
            json!([
                {"label": "Справочник Routeliner для RustGIS", "url": "https://github.com/Valery35/routeliner-rustgis/blob/main/doc/fields.md"},
                {"label": "Страница модуля", "url": HOME},
                {"label": "Руководство QGIS", "url": "https://github.com/Valery35/routeliner/blob/main/manual/manual.md"},
                {"label": "ООО «Информ++»", "url": "https://www.informpp.ru"},
            ]),
        ),
        Lang::En => (
            vec![
                "Route events and chainage for RustGIS. The tools compute as the Routeliner plugin for QGIS does, with the same tool numbers and rl_* fields.",
                "Developed with the support of Inform++ LLC (www.informpp.ru).",
            ],
            json!([
                {"label": "Routeliner for RustGIS field reference", "url": "https://github.com/Valery35/routeliner-rustgis/blob/main/doc/fields.md"},
                {"label": "Plugin page", "url": HOME},
                {"label": "QGIS manual", "url": "https://github.com/Valery35/routeliner/blob/main/manual/manual_en.md"},
                {"label": "Inform++ LLC", "url": "https://www.informpp.ru"},
            ]),
        ),
    };
    let report = if section == Some("Documentation") {
        links
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|link| {
                Some(format!(
                    "{}\n{}",
                    link["label"].as_str()?,
                    link["url"].as_str()?
                ))
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    } else {
        format!(
            "Routeliner {}\n\n{}",
            env!("CARGO_PKG_VERSION"),
            text.join("\n\n")
        )
    };
    json!({"ok": {
        "report": report,
        "title": "Routeliner",
        "version": env!("CARGO_PKG_VERSION"),
        "text": text,
        "links": links,
    }})
}

impl Product for Routeliner {
    fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    fn options(&self) -> &Options {
        &OPTIONS
    }

    fn store(&self) -> Store {
        Store::new(rustgis_kit::store::temp_home("routeliner").join("bodies"))
    }

    fn compute(&self, tool: &Tool, values: &J, lang: Lang) -> Result<(J, Vec<String>), Failure> {
        crate::tools::run(tool, values, lang)
    }

    /// 1.01 без входных слоёв: пример строится в метрах EPSG:32640, итог
    /// уходит в RustGIS в этих метрах с членом `crs`.
    fn native_frame(&self, tool: &Tool) -> Option<String> {
        (tool.name == "demo").then(|| crate::core::demo::CRS.to_string())
    }

    fn command(&self, host: &mut dyn Call, req: &J, lang: Lang) -> J {
        match req["id"].as_str().unwrap_or("") {
            "about" => about(lang, rustgis_kit::host::params_of(req)["section"].as_str()),
            id => match self.live_of(id) {
                Some(live) => {
                    let params = rustgis_kit::host::params_of(req);
                    self.live.start(self, host, live, &params, lang)
                }
                None => no_command(id, lang),
            },
        }
    }

    fn event(&self, host: &mut dyn Call, name: &str) {
        if name == "layers" {
            self.live.changed(self, host);
        }
    }
}

/// Основа `plugin.json`: всё, кроме описаний инструментов и команд, их строит
/// [`manifest`].
pub const MANIFEST: &str = r#"{
  "id": "routeliner",
  "name": "Routeliner",
  "version": "0.2.7",
  "description": "Route events and chainage for RustGIS. Routes are assembled from shuffled parts, chainage comes from a ledger with station equations or from control points, and every record that cannot be placed goes to the error table with its reason. The tools compute as the Routeliner plugin for QGIS does.",
  "author": "Inform++ LLC",
  "homepage": "https://github.com/Valery35/routeliner-rustgis",
  "license": "GPL-3.0-or-later",
  "permissions": ["files"],
  "runtime": "process",
  "session": true,
  "run": { "windows": ["bin/routeliner-rustgis.exe", "rustgis-plugin"] },
  "minRustgisVersion": "0.7.0",
  "commands": [
    { "id": "about", "label": "About", "help": "About the extension: version, a short description and links.", "icon": "about", "form": [{"name": "section", "kind": "choice", "label": "Section", "choices": ["Overview", "Documentation"], "default": "Overview", "tabs": true}] }
  ],
  "i18n": {
    "ru": {
      "Route events and chainage for RustGIS. Routes are assembled from shuffled parts, chainage comes from a ledger with station equations or from control points, and every record that cannot be placed goes to the error table with its reason. The tools compute as the Routeliner plugin for QGIS does.": "События на маршрутах и пикетаж для RustGIS. Маршруты собираются из перепутанных частей, пикетаж берётся из ведомости с пикетажными уравнениями или по контрольным точкам, а каждая запись, которую нельзя поставить, попадает в таблицу ошибок с причиной. Инструменты считают так же, как модуль QGIS Routeliner.",
      "About": "О программе",
      "Help": "Справка",
      "Overview": "Сведения",
      "Documentation": "Документация",
      "Section": "Раздел",
      "About the extension: version, a short description and links.": "О расширении: версия, краткое описание и ссылки."
    }
  }
}
"#;

/// Поля, скрытые в окне RustGIS: (инструмент Processing, ключ), `*` - у
/// всех. У слоёв RustGIS нет M, пикетаж из M там не работает, расчёт
/// берёт умолчания из `tools.json`.
pub const HIDDEN: &[(&str, &str)] = &[("*", "USE_M"), ("*", "M_FACTOR")];

/// Значок команд 3.01 и 3.02 из набора RustGIS (`ALL` в `icons.rs`).
const LIVE_ICON: &str = "run";

/// Строка окна 1.01 в RustGIS: пример ложится в проект слоями.
const DEMO_SUMMARY: (&str, &str) = (
    "Puts the demo example into the project as layers and tables: four routes, the ledger, point and line events and defects with reference answers, and runs it through the extension tools.",
    "Кладёт демонстрационный пример в проект слоями и таблицами: четыре маршрута, ведомость, точечные и линейные события и дефекты с эталонными ответами, и прогоняет его через инструменты расширения.",
);

/// Complete the host forms from the QGIS catalog, preserving QGIS field order.
fn align_fields(
    t: &mut J,
    catalog: &Catalog,
    ru: &mut serde_json::Map<String, J>,
) -> Result<(), String> {
    let source = catalog
        .by_rg_id(t["id"].as_str().unwrap_or(""))
        .ok_or("Unknown tool")?;
    let fields = t["params"].as_array_mut().ok_or("Missing parameters")?;
    for p in &source.params {
        if let Some(field) = fields.iter_mut().find(|f| f["name"] == p.rg_name()) {
            if !p.optional {
                field["required"] = json!(true);
            }
        } else if source.name == "profile_table" && p.key == "RASTERS" {
            let label = "Elevation grid (GeoTIFF or GeoPackage)";
            fields.push(json!({"name": p.rg_name(), "label": label, "kind": "file",
                "mode": "path", "extensions": ["tif", "tiff", "gpkg"]}));
            ru.insert(label.into(), json!("Растр высот (GeoTIFF или GeoPackage)"));
        } else if source.name == "profile_drawing" && matches!(p.key.as_str(), "ROWS" | "ORIGIN") {
            let (help, hint) = if p.key == "ROWS" {
                (
                    "JSON array of rows: [title, type, source, decimals, height, line]. The default is the Pipeline template.",
                    "Массив JSON со строками [заголовок, тип, источник, знаки, высота, линия]. По умолчанию используется шаблон «Трубопровод».",
                )
            } else {
                (
                    "Enter [Easting, Northing] in metres in the profile calculation UTM zone.",
                    "Введите [X, Y] в метрах в зоне UTM расчёта профиля.",
                )
            };
            let label = p.label.get(Lang::En);
            let mut field =
                json!({"name": p.rg_name(), "label": label, "kind": "text", "help": help});
            if p.key == "ROWS" {
                field["required"] = json!(true);
                field["default"] = json!(
                    p.default
                        .as_ref()
                        .ok_or("Missing QGIS ROWS template")?
                        .to_string()
                );
            }
            fields.push(field);
            ru.insert(label.into(), json!(p.label.get(Lang::Ru)));
            ru.insert(help.into(), json!(hint));
        }
    }
    fields.sort_by_key(|field| {
        source
            .params
            .iter()
            .position(|p| field["name"] == p.rg_name())
    });
    if source.name == "profile_table" {
        let first = fields.iter().position(|f| f["name"] == "rasters")
            .ok_or("Missing elevation grid")?;
        let label = "Second elevation grid (same band)";
        fields.insert(first + 1, json!({
            "name": "second_raster", "kind": "file", "mode": "path",
            "label": label, "extensions": ["tif", "tiff", "gpkg"]
        }));
        ru.insert(label.into(), json!("Второй растр высот (тот же канал)"));
    }
    Ok(())
}

/// `plugin.json` с инструментами, командами и переводами их строк.
pub fn manifest(catalog: &Catalog) -> Result<String, String> {
    let (mut tools, mut ru) =
        rustgis_kit::manifest::tools_section_hiding(catalog, &OPTIONS, HIDDEN);
    for t in &mut tools {
        align_fields(t, catalog, &mut ru)?;
        if t["id"] == "check-routes"
            && let Some(param) = t["params"].as_array_mut().and_then(|a| a.iter_mut().find(|v| v["name"]=="routes"))
        {
            param["measures"] = json!(true);
            param["verticalCrs"] = json!(true);
        }
        let number = t["name"]
            .as_str()
            .and_then(|name| name.split_once('.'))
            .map(|(group, _)| group);
        let (en, label) = match number {
            Some("1") => ("1. Preparation", "1. Подготовка"),
            Some("2") => ("2. Events by station", "2. События по пикетам"),
            Some("4") => ("4. Chainage and locating", "4. Пикетаж и привязка"),
            Some("5") => ("5. Profiles", "5. Профили"),
            _ => return Err(format!("Missing toolbox group for {}", t["name"])),
        };
        t["toolbox"] = json!(format!("{} › {en}", OPTIONS.toolbox));
        ru.insert(en.into(), json!(label));
        if t["id"] == "demo" {
            t["summary"] = json!(DEMO_SUMMARY.0);
            ru.insert(DEMO_SUMMARY.0.into(), json!(DEMO_SUMMARY.1));
        }
    }
    // 3.01 и 3.02 - команды сессии с окном полей инструмента модуля
    let live_opts = Options {
        toolbox: OPTIONS.toolbox,
        offered: &["live_point_events", "live_line_events"],
        xy_tables: &[],
    };
    let (live, live_ru) = rustgis_kit::manifest::tools_section_hiding(catalog, &live_opts, HIDDEN);
    ru.extend(live_ru);
    let mut lines = Vec::new();
    for mut t in live {
        align_fields(&mut t, catalog, &mut ru)?;
        // Live bindings read project layers through host.layers and layer features.
        if let Some(fields) = t["params"].as_array_mut() {
            for field in fields {
                if field["kind"] == "layer" {
                    field["kind"] = json!("vectorLayer");
                }
            }
        }
        let id = t["id"].as_str().unwrap_or("").to_string();
        let cmd = json!({
            "id": id, "label": t["name"], "help": t["summary"], "icon": LIVE_ICON,
            "form": t["params"],
        });
        lines.push(serde_json::to_string(&cmd).map_err(|e| e.to_string())?);
    }
    let base = MANIFEST.replacen(
        "}\n  ],\n  \"i18n\"",
        &format!("}},\n    {}\n  ],\n  \"i18n\"", lines.join(",\n    ")),
        1,
    );
    let tab = json!({"label": "Routeliner", "groups": [{"label": "Help", "items": ["about"]}]});
    rustgis_kit::manifest::splice_all(&base, &tools, Some(&tab), &ru)
}
