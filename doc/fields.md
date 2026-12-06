# Routeliner · Справочник инструментов и полей / Tool and field reference

QGIS 0.5.4 · Routeliner для RustGIS 0.2.5

| № | Инструмент / Tool | RustGIS ID |
|---|---|---|
| 1.01 | Демонстрационный пример / Demo example | `demo` |
| 1.02 | Проверка маршрутов / Route check | `check-routes` |
| 1.03 | Калибровка маршрутов / Calibrate routes | `calibrate-routes` |
| 2.01 | Точечные события / Point events | `point-events` |
| 2.02 | Участки (линейные события) / Sections (line events) | `line-events` |
| 3.01 | Динамический слой точечных событий / Live layer of point events | `live-point-events` |
| 3.02 | Динамический слой участков / Live layer of sections | `live-line-events` |
| 4.01 | Пикетная разбивка / Picket stakeout | `pickets` |
| 4.02 | Привязка точек к маршрутам / Locate points on routes | `locate-points` |
| 5.01 | Таблица профиля / Profile table | `profile-table` |
| 5.02 | Чертёж профиля / Profile drawing | `profile-drawing` |

Для команд 3.01 и 3.02 выберите таблицу событий и ведомость, загруженные в проект как векторные слои.

For commands 3.01 and 3.02, load the event and ledger tables as vector layers in the project.

## Параметры / Parameters

Прочерк означает, что поля нет в форме RustGIS. Выходные слои создаются в проекте. О различиях в обработке геометрии, растров и чертежей см. [ограничения расширения](../README.md).

A dash marks a parameter omitted from the RustGIS form. Output layers are added to the project. See the [extension guide](../README.en.md) for geometry, raster and drawing limitations.

| QGIS | RustGIS | Подпись / Label | Инструменты / Tools |
|---|---|---|---|
| `FOLDER` | — | Папка для примера / Folder for the example | 1.01 |
| `N_POINTS` | `n_points` | Количество случайных точечных событий / Number of random point events | 1.01 |
| `SEED` | `seed` | Зерно случайных чисел / Random seed | 1.01 |
| `RUN` | `run` | Сразу прогнать через модуль и сравнить с эталоном / Run through the plugin at once and compare with the reference | 1.01 |
| `ROUTES` | `routes` | Слой маршрутов (линии) / Route layer (lines) | 1.02, 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `ROUTE_ID` | `route_id` | Поле ID маршрута / Route ID field | 1.02, 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `SNAP` | `snap` | Допуск стыковки частей, м / Part joint tolerance, m | 1.02, 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `ALLOW_GAPS` | `allow_gaps` | Разрешить разрывы (участок через разрыв выдаётся мультилинией) / Allow gaps (a section across a gap comes out as a multi-line) | 1.02, 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `USE_Z` | `use_z` | Длина по 3D (с учётом Z) / 3D length (with Z) | 1.02, 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `REVERSE` | `reverse` | Обратное направление маршрутов / Reverse route direction | 1.02, 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `OUTPUT` | — | Собранные маршруты / Assembled routes | 1.02 |
| `ERRORS` | `errors` | Ошибки / Errors | 1.02, 1.03, 2.01, 2.02, 4.02 |
| `FORMAT` | `format` | Запись пикета / Station notation | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `PICKET` | `picket` | Длина пикета, м / Picket length, m | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `START` | `start` | Пикет начала маршрута (без ведомости), м / Route start station (without a ledger), m | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `LEDGER` | `ledger` | Пикетажная ведомость (необязательно) / Chainage ledger (optional) | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `LG_ROUTE` | `lg_route` | Ведомость: поле ID маршрута / Ledger: route ID field | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `LG_STATION` | `lg_station` | Ведомость: поле пикета / Ledger: station field | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `LG_MEASURE` | `lg_measure` | Ведомость: поле метража (мера по оси) / Ledger: distance field (measure along the axis) | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `LG_AHEAD` | `lg_ahead` | Ведомость: поле пикета вперёд (уравнение) / Ledger: station ahead field (equation) | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `LG_SYSTEM` | `lg_system` | Ведомость: поле системы пикетажа / Ledger: chainage system field | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `SYSTEM` | `system` | Система пикетажа (значение поля системы) / Chainage system (value of the system field) | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `USE_M` | — | Пикетаж из M-значений геометрии маршрута / Chainage from the M values of the route geometry | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `M_FACTOR` | — | Метров в единице M (1000, если M в километрах) / Metres per M unit (1000 if M is in kilometres) | 1.03, 2.01, 2.02, 3.01, 3.02, 4.01, 4.02, 5.01 |
| `CONTROL` | `control` | Контрольные точки с пикетами (необязательно) / Control points with stations (optional) | 1.03 |
| `CT_STATION` | `ct_station` | Контрольные точки: поле пикета / Control points: station field | 1.03 |
| `CT_ROUTE` | `ct_route` | Контрольные точки: поле ID маршрута (необязательно) / Control points: route ID field (optional) | 1.03 |
| `CT_RADIUS` | `ct_radius` | Радиус поиска контрольных точек, м / Search radius for control points, m | 1.03 |
| `OUT_M` | `out_m` | M-значения результата / M values of the result | 1.03, 2.01, 2.02, 4.01 |
| `OUTPUT` | — | Калиброванные маршруты / Calibrated routes | 1.03 |
| `EVENTS` | `events` | Таблица событий (слой, CSV, Excel) / Event table (layer, CSV, Excel) | 2.01, 2.02, 3.01, 3.02 |
| `EV_ROUTE` | `ev_route` | События: поле ID маршрута / Events: route ID field | 2.01, 2.02, 3.01, 3.02 |
| `EV_FROM` | `ev_from` | События: поле пикета / Events: station field | 2.01, 3.01 |
| `EV_OFFSET` | `ev_offset` | События: поле смещения от оси, м / Events: offset from the axis field, m | 2.01, 2.02, 3.01, 3.02 |
| `OFFSET_RIGHT` | `offset_right` | Положительное смещение вправо по ходу / Positive offset to the right of the route direction | 2.01, 2.02, 3.01, 3.02 |
| `EV_SECTION` | `ev_section` | События: поле номера участка (для обратных вставок) / Events: section number field (for backward equations) | 2.01, 2.02, 3.01, 3.02 |
| `OUTPUT` | — | События на маршрутах / Events on routes | 2.01, 2.02 |
| `EV_FROM` | `ev_from` | События: поле пикета начала / Events: start station field | 2.02, 3.02 |
| `EV_TO` | `ev_to` | События: поле пикета конца / Events: end station field | 2.02, 3.02 |
| `NAME` | `name` | Имя слоя / Layer name | 3.01, 3.02 |
| `STEP` | `step` | Шаг разбивки, м / Stakeout step, m | 4.01 |
| `OUTPUT` | — | Пикеты / Pickets | 4.01 |
| `POINTS` | `points` | Точки / Points | 4.02 |
| `PT_ROUTE` | `pt_route` | Точки: поле ID маршрута (необязательно) / Points: route ID field (optional) | 4.02 |
| `RADIUS` | `radius` | Радиус поиска, м (0 без ограничения) / Search radius, m (0 for no limit) | 4.02 |
| `OUTPUT` | — | Точки с пикетами / Points with stations | 4.02 |
| `ROUTE_LIST` | `route_list` | Маршруты через запятую (пусто - все) / Routes separated by commas (empty - all) | 5.01 |
| `RASTERS` | `rasters` (GeoTIFF) | Растры (рельеф, проектная поверхность, пласт) / Rasters (terrain, design surface, seam) | 5.01 |
| `BAND` | `band` | Номер канала растров / Raster band number | 5.01 |
| `PICKET_STEP` | `picket_step` | Точки на целых пикетах через, м (0 - нет) / Points at whole pickets every, m (0 - none) | 5.01 |
| `STEP` | `step` | Точки с постоянным шагом, м (0 - нет) / Points with a constant step, m (0 - none) | 5.01 |
| `VERTICES` | `vertices` | Вершины оси / Axis vertices | 5.01 |
| `POIS` | `pois` | События на профиль: точки (необязательно) / Events for the profile: points (optional) | 5.01 |
| `POI_LABEL` | `poi_label` | События: поле подписи / Events: label field | 5.01 |
| `CORRIDOR` | `corridor` | События: коридор от оси, м / Events: corridor from the axis, m | 5.01 |
| `OUTPUT` | — | Таблица профиля / Profile table | 5.01 |
| `TABLE` | `table` | Таблица профиля (результат 5.01) / Profile table (result of 5.01) | 5.02 |
| `ROUTE` | `route` | Маршрут (пусто - первый в таблице) / Route (empty - the first in the table) | 5.02 |
| `GROUND` | `ground` | Поле отметки земли {ground} / Ground level field {ground} | 5.02 |
| `DESIGN` | `design` | Поле проектной отметки {design} / Design level field {design} | 5.02 |
| `PIPE` | `pipe` | Поле отметки трубы или оси {pipe} (пусто - z_axis) / Pipe or axis level field {pipe} (empty - z_axis) | 5.02 |
| `D` | `d` | Наружный диаметр трубы {d}, м / Pipe outer diameter {d}, m | 5.02 |
| `BASE` | `base` | Толщина основания {base}, м / Bedding thickness {base}, m | 5.02 |
| `ROWS` | `rows` | Строки сетки профиля / Profile grid rows | 5.02 |
| `SECTIONS` | `sections` | Участки для текстовых строк (необязательно) / Sections for text rows (optional) | 5.02 |
| `SEC_ROUTE` | `sec_route` | Участки: поле ID маршрута / Sections: route ID field | 5.02 |
| `SEC_FROM` | `sec_from` | Участки: поле меры начала / Sections: start measure field | 5.02 |
| `SEC_TO` | `sec_to` | Участки: поле меры конца / Sections: end measure field | 5.02 |
| `PLAN` | `plan` | Точки для развёрнутого плана (результат 4.02, необязательно) / Points for the straightened plan (result of 4.02, optional) | 5.02 |
| `PLAN_LABEL` | `plan_label` | План: поле подписи / Plan: label field | 5.02 |
| `H_SCALE` | `h_scale` | Масштаб по горизонтали 1: / Horizontal scale 1: | 5.02 |
| `V_SCALE` | `v_scale` | Масштаб по вертикали 1: / Vertical scale 1: | 5.02 |
| `HORIZON` | `horizon` | Условный горизонт, м (пусто - автоматически) / Datum, m (empty - automatic) | 5.02 |
| `GRADE_TOL` | `grade_tol` | Допуск выделения уклонов, м / Grade detection tolerance, m | 5.02 |
| `MIN_GAP` | `min_gap` | Наименьший промежуток между подписями, мм / Smallest gap between labels, mm | 5.02 |
| `ORIGIN` | `origin` | Левый нижний угол профиля над сеткой (пусто - под маршрутом) / Lower left corner of the profile above the grid (empty - below the routes) | 5.02 |
| `LINES` | — | Профиль, линии / Profile, lines | 5.02 |
| `TEXTS` | — | Профиль, подписи / Profile, labels | 5.02 |

### 5.02 · Ввод строк и координат / Grid rows and anchor

`ROWS` — массив строк из шести ячеек. Пример одной строки / Example of a single station row: `[["Пикет","station","","0","20","0"]]`.
`ORIGIN` — координаты X и Y в метрах зоны UTM расчёта профиля / Easting and northing in the calculation UTM zone: `[500000,6000000]`.
В поле ROWS подставлен шаблон «Трубопровод». Пустое поле ORIGIN размещает чертёж под маршрутом. ROWS starts with the Pipeline template. An empty ORIGIN uses automatic placement.

## Поля результатов / Output attributes

В таблице приведены колонки эталонных результатов, включая поля исходных записей примера. Для 3.01 и 3.02 схемы совпадают с 2.01 и 2.02. Инструмент 1.01 создаёт набор демонстрационных слоёв и журнал самопроверки.

The table includes attributes inherited from the example inputs. Live layers 3.01 and 3.02 use the schemas of 2.01 and 2.02. Tool 1.01 adds demo layers and a self-check report.

| № | Выход / Output | Поля примера / Example attributes |
|---|---|---|
| 1.02 | `OUTPUT` | `route_id`, `length`, `parts`, `gaps`, `gap_max` |
| 1.02 | `ERRORS` | `rl_route`, `rl_error`, `rl_message` |
| 1.03 | `OUTPUT` | `route_id`, `length`, `st_from`, `st_to`, `pk_from`, `pk_to`, `sections`, `equations`, `source` |
| 1.03 | `ERRORS` | `rl_route`, `rl_error`, `rl_message` |
| 2.01 | `OUTPUT` | `rl_m`, `rl_pk`, `rl_x`, `rl_y`, `rl_azimuth` |
| 2.01 | `ERRORS` | `rl_route`, `rl_error`, `rl_message` |
| 2.02 | `OUTPUT` | `rl_m_from`, `rl_m_to`, `rl_length`, `rl_pk_from`, `rl_pk_to`, `rl_swapped` |
| 2.02 | `ERRORS` | `rl_route`, `rl_error`, `rl_message` |
| 4.01 | `OUTPUT` | `route_id`, `pk`, `station`, `m`, `section`, `azimuth`, `km` |
| 4.02 | `OUTPUT` | `rl_route`, `rl_m`, `rl_pk`, `rl_offset`, `rl_side` |
| 4.02 | `ERRORS` | `rl_route`, `rl_error`, `rl_message` |
| 5.01 | `OUTPUT` | `route_id`, `n`, `kind`, `m`, `station`, `station_ahead`, `pk`, `section`, `x`, `y`, `z_axis`, `turn`, `label`, `z_<GeoTIFF>` |
| 5.02 | `LINES` | `kind`, `row`, `color`, `width` |
| 5.02 | `TEXTS` | `text`, `kind`, `rot`, `size`, `halign`, `valign` |

[Схемы результатов и примеры QGIS](https://github.com/Valery35/routeliner/blob/main/manual/manual.md) · [QGIS output schemas and examples](https://github.com/Valery35/routeliner/blob/main/manual/manual_en.md) · [Эталонные результаты по инструментам / Reference outputs by tool](../fixtures/tool_runs.json)
