# Публикация выпусков Routeliner для RustGIS

Журнал публикаций расширения Routeliner для RustGIS. Заведён 16 ноября
2026 года. Общие правила и группы площадок - журнал
`C:\Dev\planetx-lite\doc\PUBLISH.md` и навык `publish-release`, о модуле
QGIS - `C:\Dev\routeliner\doc\PUBLISH.md`.

## Правила

- Тег выпуска `rustgis-v<номер>`, название «Routeliner для RustGIS <номер>».
- К выпуску прикрепляется пакет `routeliner-<номер>.rgplugin`, его собирает
  `scripts/package.ps1`.
- Dropbox `ИИ\Routeliner` - пакет последнего выпуска, прежние в `arhiv`.
  Архивы модуля QGIS лежат там же и не трогаются.
- Telegram - сообщение автору с кнопкой «Подготовить пост» по выпуску
  GitHub (`.github/workflows/telegram-release.yml`, секреты заводит автор).
- Тексты - `site/release_<номер>.md` и `site/posts_<номер>_social.md`.

## Журнал

### Routeliner для RustGIS 0.2.5 — 6 декабря 2026 года

[Windows-пакет и описание](https://github.com/Valery35/routeliner-rustgis/releases/tag/rustgis-v0.2.5), 1 632 458 байт. SHA-256 `05de663830fd642ef8b0b0f70632786b9023b8dfc4e0a373b76c1ed69519e844` сверена после скачивания. [Тесты Windows и упаковка](https://github.com/Valery35/routeliner-rustgis/actions/runs/47644022756). [Заявка на обновление каталога](https://github.com/opengeos/rustgis-plugins/pull/122). [Страница расширения](https://valery35.github.io/routeliner-rustgis/site/routeliner_rustgis_landing.html) обновлена до 0.2.5 и встроена в informpp.ru. [Тексты анонса](../site/posts_rustgis_0.2.5_social.md).

### Routeliner для RustGIS 0.2.0 — 2 декабря 2026 года

[Выпуск](https://github.com/Valery35/routeliner-rustgis/releases/tag/rustgis-v0.2.0) · [Пакет](https://github.com/Valery35/routeliner-rustgis/releases/download/rustgis-v0.2.0/routeliner-0.2.0.rgplugin) · [Справочник](https://github.com/Valery35/routeliner-rustgis/blob/rustgis-v0.2.0/doc/fields.md)

SHA-256 пакета после скачивания с GitHub — `851e86aec0dfe05fa8844913708e8549aa2f3fa2130a7a00f09eb3d13b0a76fc`.

[Страница RustGIS](https://www.informpp.ru/главная-страница/routeliner/routeliner-для-rustgis) и [страница QGIS](https://www.informpp.ru/главная-страница/routeliner/qgis-routeliner) показывают страницы из GitHub Pages этого репозитория. Блок QGIS обновлён и опубликован в Google Сайтах.

### Routeliner для RustGIS 0.1.1 - 16 ноября 2026 года

Тег `rustgis-v0.1.1`, по слову автора «Выпускай и подавай».
`minRustgisVersion` 0.6.0 (решение автора «Растгис предлагаю минимальный
0.6.0 всюду»), расчёт тот же, что в 0.1.0. Соцсети не публиковались -
выпуск без новых возможностей.

| Площадка | Запись |
|---|---|
| GitHub | https://github.com/Valery35/routeliner-rustgis/releases/tag/rustgis-v0.1.1 - пакет `routeliner-0.1.1.rgplugin`, SHA-256 bd0cd700...4b24, исходники 08d3541 |
| Dropbox | `ИИ\Routeliner\routeliner-0.1.1.rgplugin`, 0.1.0 в `arhiv` |
| RustGIS автора | установлено 0.1.1 (`rustgis-cli plugins install`) |
| Каталог RustGIS | заявка https://github.com/opengeos/rustgis-plugins/pull/67 - `registry/routeliner.json`, категории Vector и Analysis, ветка форка `patch-3` |
| Сайт informpp.ru | 16.11.2026 по слову автора «Делай сам, не жди моего слова» - https://www.informpp.ru/главная-страница/routeliner-rustgis и страница модуля https://www.informpp.ru/главная-страница/qgis-routeliner, код блоков «Встроить» собирает `site/build_site.py` |

### Routeliner для RustGIS 0.1.0 - 16 ноября 2026 года

Тег `rustgis-v0.1.0`, по слову автора «Публикуй и в мой растгис
добавляй». Восемь инструментов модуля 0.5.2, своя вкладка ленты. Сайт -
по слову автора позже, «Иногда» не публиковалось. Тексты -
`site/release_0.1.0.md`, `site/posts_0.1.0_social.md`.

| Площадка | Запись |
|---|---|
| GitHub | https://github.com/Valery35/routeliner-rustgis/releases/tag/rustgis-v0.1.0 - пакет `routeliner-0.1.0.rgplugin`, SHA-256 6452a422...e749 |
| Dropbox | `ИИ\Routeliner\routeliner-0.1.0.rgplugin`, прежних пакетов расширения не было |
| RustGIS автора | установлено 0.1.0 (`rustgis-cli plugins install`), тот же SHA-256 |
| Telegram | сообщение автору по выпуску - workflow «Telegram о выпуске» отработал, https://github.com/Valery35/routeliner-rustgis/actions/runs/43763619749 |
| Mastodon | https://en.osm.town/@Vaery35/117622572608039329 |
| X | https://x.com/Valery35/status/2122079341395796254 |
| LinkedIn | https://www.linkedin.com/feed/update/urn:li:activity:7527845455574102016/ |
| Facebook | https://www.facebook.com/valery35/posts/pfbid0ux6VQ3SfELB67xYijNaoNvsnFYNLKh1GX64imgvc5WBaudCxC478bGEUB3oC18ngl |
| ВК | https://vk.ru/wall-241229428_80 |
| Сайт informpp.ru | не публиковалось - по слову автора позже |

### Общий выпуск руководств, 13 декабря 2026 года

[Выпуск на GitHub](https://github.com/Valery35/Valery35/releases/tag/manuals-2026-12-13) · [Комплект PDF и HTML](https://github.com/Valery35/Valery35/releases/download/manuals-2026-12-13/InformPP-GIS-Manuals-2026-12-13.zip)

13 вариантов программ, 13 русских и 12 английских руководств. К существующим выпускам добавлены PDF. Файлы программ и номера версий сохранены.

[VK](https://vk.ru/wall-241229428_92) · [Mastodon](https://en.osm.town/@Vaery35/117776469438005681) · [X](https://x.com/Valery35/status/2131928284867052014) · [Facebook](https://www.facebook.com/valery35/posts/pfbid036N3NWN7a7KupTTgXxPSyTRpkXcHL1h4Q2GKUAxy8srP2hiEe1WcFYWXzcY7sCPsjl) · [Telegram](https://t.me/qgis_isolines/272) · [LinkedIn](https://www.linkedin.com/feed/update/urn:li:activity:7537693988284461057/)

Telegram @rustgis не принял анонс. Бот не входит в канал.

- Routeliner-RustGIS 0.2.5 · [PDF RU](https://github.com/Valery35/routeliner-rustgis/releases/download/rustgis-v0.2.5/Routeliner-RustGIS.pdf) · [PDF EN](https://github.com/Valery35/routeliner-rustgis/releases/download/rustgis-v0.2.5/Routeliner-RustGIS_en.pdf)
