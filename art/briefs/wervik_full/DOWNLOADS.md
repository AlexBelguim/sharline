# Wervik full map: downloads (phase A)

Every file fetched for phase A, on 2026-10-11, with its source, licence and size. The raw files stay outside the
repository, in the session scratch folder `wervik_raw/` (paths below are relative to it). Only small derived files
are committed (see `DATA.md`). The scripts that fetched them are in `src/` (`fetch*.py`, `commons.py`,
`panoramax.py`); each one appends its requests to a `downloads.tsv` log, and `src/dl_summary.py` totals it.

**Total: about 115 MB** (80.7 MB logged in `downloads.tsv`, the 33.4 MB OpenStreetMap extract, and about 1 MB of
Wikimedia Commons API listings), far below the 3 GB cap. No Google Maps, Street View or Earth material was opened,
traced or downloaded. Mapillary was not used (it needs an access token).

## Map and elevation data

| File (in `wervik_raw/`) | Source and request | Licence | Size | Date |
|---|---|---|---:|---|
| `osm/wervik_osm.json` | OpenStreetMap via the Overpass API (`overpass-api.de`): all ways and multipolygons in the bbox 50.765–50.800 N, 3.000–3.075 E, plus tagged amenity, rail, historic, tourism, natural, man_made, place and bridge nodes. `osm_base` 2026-10-11T15:54:26Z. | ODbL 1.0, © OpenStreetMap contributors | 33.4 MB | 2026-10-11 |
| `grb/GBG.geojson` | GRB *gebouw aan de grond* (building footprints), WFS `https://geo.api.vlaanderen.be/GRB/wfs`, `typeNames=GRB:GBG`, bbox L72 54500,162800 – 57260,164580, GeoJSON in EPSG:31370 | Modellicentie Gratis Hergebruik (Digitaal Vlaanderen) | 3.3 MB | 2026-10-11 |
| `grb/ADP.geojson` | GRB *administratief perceel* (parcels), same service and bbox | idem | 3.5 MB | 2026-10-11 |
| `grb/WBN.geojson` | GRB *wegbaan* (road surfaces) | idem | 0.8 MB | 2026-10-11 |
| `grb/WGO.geojson` | GRB *wegopdeling* (road division lines) | idem | 1.9 MB | 2026-10-11 |
| `grb/Wegsegment.geojson` | GRB road segments (Wegenregister) | idem | 0.6 MB | 2026-10-11 |
| `grb/GBA.geojson` | GRB *gebouwaanhorigheid* (canopies, building attachments) | idem | 0.2 MB | 2026-10-11 |
| `grb/WTZ.geojson` | GRB *watergang* (water surfaces) | idem | 0.2 MB | 2026-10-11 |
| `grb/KNW.geojson` | GRB *kunstwerk* (quays, bridges, other structures) | idem | 36 kB | 2026-10-11 |
| `grb/SBN.geojson` | GRB *spoorbaan* (rail bed) | idem | 17 kB | 2026-10-11 |
| `grb/TRN.geojson` | GRB *terrein* (land cover) | idem | 15 kB | 2026-10-11 |
| `dhmv/dtm_1m.tif` | DHMV II DTM 1 m, WCS `https://geo.api.vlaanderen.be/DHMV/wcs`, `CoverageId=DHMVII_DTM_1m`, same bbox (2760 × 1780 px, float32) | Modellicentie Gratis Hergebruik | 20.2 MB | 2026-10-11 |
| `dhmv/dsm_1m.tif` | DHMV II DSM 1 m, `CoverageId=DHMVII_DSM_1m`, same bbox | idem | 20.2 MB | 2026-10-11 |
| `ortho/omw_0p5m.jpg` | Orthophoto mosaic, medium scale, winter, colour, most recent (`OMWRGBMRVL`, layer `Ortho`), WMS GetMap tiles at 0.5 m/px over the same bbox (5520 × 3560 px). Flight date at the town hall: 2025 winter (`Vliegdagcontour` reports 6/3/2025). | idem | 7.6 MB | 2026-10-11 |
| `ortho/omw_centre_0p25m.jpg` | The same mosaic at 0.25 m/px over the centre (L72 56200,163600 – 56900,164250) | idem | 2.4 MB | 2026-10-11 |
| `caps/*` | Capabilities, coverage description, hit count and flight-date queries of the three services | idem | 0.2 MB | 2026-10-11 |

The Flemish services are free to use; their terms are linked from the capabilities
(`https://www.vlaanderen.be/digitaal-vlaanderen/onze-oplossingen/geografische-webdiensten/gebruiksrecht-en-privacyverklaring-geografische-webdiensten`).
The data is under the *Modellicentie Gratis Hergebruik* v1.0 (free reuse, including commercial, with attribution).

## Photos

All photos were fetched as thumbnails (at most 1280 or 1600 px wide) for the reference board; none is committed
except as part of `REFERENCE_BOARD.jpg`. `upload.wikimedia.org` rate-limited this connection (HTTP 429), so the
same thumbnails were fetched through `commons.wikimedia.org/w/thumb.php`, one at a time with a pause.

| Group (in `wervik_raw/`) | Source | Licences | Files | Size |
|---|---|---|---:|---:|
| `commons/img/` | Wikimedia Commons: the town hall square, Steenakker, Leiestraat and station heritage photos of Onroerend Erfgoed, the church, river, bridge, station, tobacco museum, windmill and De Balokken photos by named Commons authors. Per-photo author, licence and page are in `commons/downloads.tsv` and in `CREDITS.md`. | CC BY 2.5 / 3.0 / 4.0, CC BY-SA 2.0 / 3.0 / 4.0, public domain | 55 | 17.0 MB |
| `commons/list_*.json` | Commons API category and search listings (metadata only) | n/a | 14 | ~1 MB |
| `panoramax/img/` | Panoramax 360° street pictures (`api.panoramax.xyz`, served by `panoramax.ign.fr` and `panoramax.openstreetmap.fr`): Leiestraat 3faf9861, Vrijdagmarkt 111c990a, road bridge 5e189363 (Métropole Européenne de Lille, 2026-04-14), Steenakker 2e3cf982 and 75691f76, station 137f04b7 (Mizuna, 2024-10-15) | Licence Ouverte 2.0 (etalab-2.0); CC BY-SA 4.0 | 6 | 1.4 MB |
| `panoramax/*.json` | Panoramax search results around the square, Steenakker, bridge, station, Vrijdagmarkt (metadata only) | n/a | 8 | 1.2 MB |

## Not used

- **Mapillary:** needs an account token; skipped.
- **3D GRB (LOD2 building models):** only offered as per-municipality packages; building heights come from DHMV II
  instead (DSM minus DTM), which is enough for massing.
- **Google Maps / Street View / Earth:** never opened (their terms forbid using the imagery to make content).
