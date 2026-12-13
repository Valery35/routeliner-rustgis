# Routeliner for RustGIS

Routeliner for RustGIS places events on routes and keeps chainage in
RustGIS the way the Routeliner plugin for QGIS does. The tool numbers, the
`rl_*` field names and the error codes are the same in the extension and
in the plugin. We port the plugin's computation to Rust step by step and
check every tool against the plugin's runs.

The Russian version of this text, with the same sections and tables, is
[README.md](README.md).

## Tools

### 5.01 · Elevations from a GeoTIFF

**Check a profile across a raster boundary**

1. Draw an alignment across the GeoTIFF edge. Set a sampling interval that places several points outside the raster.
2. Sort the result along the route. Find the last elevation and the first missing value. Stationing should continue beyond the raster edge.
3. Check any interior NoData gaps. Leave missing elevations blank. Zero may be a valid elevation.
4. Match the route and position of every sample when comparing profiles. Two tables with the same row count may have gaps at different stations.

Version 0.2.5 matched the QGIS profile at all 72 Columbia Lake stations, including missing values. Band numbering starts at 1.

| Code | Tool | In the extension |
|---|---|---|
| 1.01 | Demo example | yes, as layers and tables |
| 1.02 | Route check | yes |
| 1.03 | Calibrate routes | yes |
| 2.01 | Point events | yes |
| 2.02 | Sections (line events) | yes |
| 3.01 | Live layer of point events | yes, as a session command |
| 3.02 | Live layer of sections | yes, as a session command |
| 4.01 | Picket stakeout | yes |
| 4.02 | Locate points on routes | yes |
| 5.01 | Profile table | yes, with GeoTIFF and band selection |
| 5.02 | Profile drawing | yes, configurable grid rows and anchor |

Nine tools are available in the Routeliner processing toolbox under 1. Preparation, 2. Events by station, 4. Chainage and locating, and 5. Profiles. Use command search for live layers 3.01 and 3.02. On the Routeliner tab, choose About for the version and documentation. Requires RustGIS 0.7.0 or later.

[Tool and field reference](doc/fields.md)

Tool 1.01 puts the demo example of the plugin into the project as layers
and tables in EPSG:32640 and runs it through the extension tools at once.
The results of the self-check go next to it, and the last log line says
«CHECK PASSED» or «CHECK FAILED». The example records come from the same
random number generator as in Python, so with the same seed they match
the records of the plugin.

The live layers 3.01 and 3.02 are plugin commands.
The command window repeats the fields of 2.01 or 2.02 and the layer name.
The command puts the event layer and the error layer into the Routeliner
group. After an edit of the routes, the event table or the ledger RustGIS
sends the extension a session event, and the layer is recomputed by the
same computation.

Tool 1.02 assembles a route from all features with the same ID, orders the
parts by their joints and sends routes with a gap or a branch to the error
table. Tool 1.03 takes the chainage from control points, from a ledger with
station equations or from the length along the axis, and writes the
chainage of the start and the end of every route.

Tools 2.01 and 2.02 place the records of a table on the routes by a station
or by a pair of stations, with an offset from the axis. Tool 4.01 places the
points of whole pickets with the equations taken into account, and 4.02
finds the nearest route, the measure, the station and the offset of a
point. The result of events and locating repeats the fields of the source
record and adds the `rl_*` fields, and a record that cannot be placed goes
to the error table together with its fields.

Tool 5.01 collects the points of a longitudinal profile at the start and
the end of a route, at equations, whole pickets, axis vertices, at a
constant step and at events within a corridor from the axis. Tool 5.02
builds from this table a profile drawing in paper millimetres with an
elevation scale, a grid of rows and a straightened plan. The plugin
computes the grid row expressions as QGIS expressions, while the extension
parses them itself. It understands numbers, table fields, the four
arithmetic operations, parentheses and unary minus.

## Check against the plugin

The check uses the file `fixtures/tool_runs.json` of Routeliner 0.5.4. The
plugin script `tools/make_tool_runs.py` builds it on demo 1.01 with seed 1
in UTM zone 40N on WGS 84, and the computation is the plugin core without
QGIS. An unchanged copy of the file lies in the `fixtures` folder of this
repository, and only the plugin rebuilds it.

| Tool | Plugin runs |
|---|---|
| 1.02 | default, with gaps, in the reverse direction |
| 1.03 | ledger with chainage in M, ledger with measure in M, control points |
| 2.01 | ledger, chainage in M, offset to the right |
| 2.02 | ledger, chainage in M, measure in M |
| 4.01 | step 100 m with the ledger, step 500 m with chainage in M, step 100 m by length |
| 4.02 | radius 50 m, radius 5 m |
| 5.01 | demo without raster with events, all vertices of R1 and R3 |
| 5.02 | drawing of R1 from the 5.01 table with terrain and the 4.02 plan |

On all 20 runs the fields agree without deviation, the vertices differ by
no more than 6·10⁻¹¹ m and M by no more than 5·10⁻¹¹ m. The test
`tests/tool_runs.rs` prints these values when run with
`cargo test -- --nocapture`. The run tolerance is 10⁻⁹ for fields and
10⁻⁶ m for vertices and M, and the limit of the task is 0.001 m. The test
compares the `rl_message` explanations in Russian word for word.

Python rounds `round(x, 3)` by the exact binary value of the number and
gives an exact half to the even digit. The extension rounds the `rl_*` fields and
the ПК labels by the same rule, so a label like «ПК 14+71.24» matches the
plugin character for character.

The test `tests/rustgis.rs` checks the whole path through RustGIS for 1.02,
1.03, 2.01, 4.02 and for 5.01 followed by 5.02. The demo layers come in WGS 84 degrees without Z, as
RustGIS sends them, and the lengths, measures, coordinates and offsets agree
with the plugin run within 0.001 m.

The test `tests/demo.rs` checks the records of example 1.01 against the
plugin record `demo_seed1.json` and the self-check result against
`tool_1_01.json`. Both records lie unchanged in `tests/data`. The test
`tests/live.rs` checks 3.01 and 3.02 on a fake RustGIS. The layer matches
the result of 2.01 and 2.02, is recomputed after an edit of the table and
of a route, and stays in place without edits.

## Limits of RustGIS 0.7.0

RustGIS sends layers in WGS 84 degrees without Z and without M. The
`rustgis-kit` crate converts them to metres of the UTM zone at the middle
of the input and returns the result in degrees. This conversion and the
design of RustGIS give seven differences between the extension and the
plugin.

- Chainage from geometry M values does not work, because a RustGIS layer
  has no M. The fields «Chainage from the M values of the route geometry»
  and «Metres per M unit» are hidden in the RustGIS window, and a route
  without a ledger gets chainage by length.
- The extension computes the M values of the 1.03, 2.01, 2.02 and 4.01
  results, but they do not reach the RustGIS layer. The chainage and the
  measure stay in the result fields.
- Example 1.01 writes neither a GeoPackage nor a terrain raster, because
  the RustGIS file field only picks an input file. The raster for the
  profile self-check is built in memory and sampled bilinearly, as in QGIS.
- The binding of a live layer 3.01 or 3.02 lives in the session program
  until RustGIS closes or the extension is turned off. The project has no
  place to keep it, and after a new start of RustGIS the layer stays a
  plain one.
- In 5.01 select a GeoTIFF and its band (first band = 1). Elevations appear in `z_<filename>`. A null height means the point is outside the raster or has no usable interpolation values. Leaving the file empty keeps the route-only profile. Install the GDAL utilities (`gdalinfo`, `gdaltransform`, `gdallocationinfo`) on PATH or set `ROUTELINER_GDAL_BIN` to their folder. On Windows the extension also checks installed QGIS directories. QGIS does not need to be running. Select the resulting elevation field when drawing the profile with 5.02.
- In 5.02, enter the grid rows as JSON and the anchor as a coordinate pair in the calculation UTM zone (metres). Empty inputs use the template and automatic placement below the route. See the [field reference](doc/fields.md).
- GeoJSON has no arcs, a route comes already as segments, and the
  extension measures the length along these segments. The plugin cuts an
  arc itself, at 0.02° per chord (`CURVE_ANGLE_DEG` in
  `layers/route_source.py`).

## Build and check

The `rustgis-kit` crate comes in as a git dependency from
[github.com/Valery35/rustgis-kit](https://github.com/Valery35/rustgis-kit)
at tag v0.1.12.

```bash
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
```

The `tools` section of `plugin.json` is built from the tool descriptions.
The test `plugin_json_is_current` checks the file against the descriptions,
and the environment variable `ROUTELINER_WRITE_MANIFEST=1` with
`cargo test` rewrites it.

The script `scripts\package.ps1` builds the package. It makes a release
build and calls the packaging script of the crate from the neighbouring
folder `..\rustgis-kit`. The `dist` folder then holds the `routeliner`
folder for «Add Plugin Folder…» and the package `routeliner-0.2.5.rgplugin`
for installing from a file.

```bash
powershell -File scripts/package.ps1
```

The descriptions `fixtures/tools.json` and the runs `fixtures/tool_runs.json`
come from the plugin's `fixtures` folder unchanged. After the plugin
rebuilds its runs, both copies are replaced as a whole.

## Layout

| Folder or file | Contents |
|---|---|
| src/core | The core, a port of the plugin's `routeliner/core`. Stations, the chainage system with equations, route geometry with M, route assembly, event placement, error codes |
| src/tools | Tools on the values of a plugin run, reading routes, the ledger, events and points |
| scripts | Building the `.rgplugin` package |
| .github/workflows | A Telegram message to the author about a published release, a file shared by the plugins of the line |
| site | Release and post texts |
| src/product.rs | The `rustgis-kit` product, the About command, the base of `plugin.json` |
| src/live.rs | Live layers 3.01 and 3.02 on the extension session |
| src/pyfmt.rs | Rounding and message templates the way the plugin's Python writes them |
| fixtures | Tool descriptions and plugin runs, an unchanged copy |
| tests | The check against the runs and the path through RustGIS |

## License

GNU GPL version 3 or later, the full text is in [LICENSE](LICENSE). The
Routeliner plugin comes under GPL version 2 or later, and the extension is
built with the `rustgis-kit` crate under Apache 2.0, which is compatible
with GPL version 3.

- - -

Developed with the support of Inform++ LLC ([www.informpp.ru](https://www.informpp.ru)).

Plugin page: [github.com/Valery35/routeliner](https://github.com/Valery35/routeliner)

Routeliner for RustGIS v0.2.5
