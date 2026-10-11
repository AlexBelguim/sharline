# Wervik full map: real-world data (phase A)

![the real area](images/real_area_labelled.jpg)

This is the data side of phase A: what was downloaded, how it was processed, what the area measures, and the
clean vector layer that phase B will build from. Sources and licences are in `DOWNLOADS.md` and `CREDITS.md`. The
landmarks are in `LANDMARKS.md`, the game proposal is in `PLAN.md`.

## 1. What we got

| Data | Source | Used for |
|---|---|---|
| Streets, names, surfaces, water, landuse, rail, bridges, POIs | OpenStreetMap (Overpass extract, 2026-10-11) | street network and widths, water, rail, landuse, labels; building outlines outside Flanders |
| Building footprints (4,778 in the bbox), road surfaces, parcels | GRB, Digitaal Vlaanderen (WFS) | the building layer (Flanders), street widths |
| DTM and DSM, 1 m | DHMV II, Digitaal Vlaanderen (WCS) | terrain heights, building heights (DSM − DTM), the church tower, bridge decks |
| Orthophoto, 0.5 m and 0.25 m | Digitaal Vlaanderen winter mosaic, flown in winter 2025 | layout checks, roof colours, the labelled map |
| Photos | Wikimedia Commons (55), Panoramax 360° street pictures (6) | `REFERENCE_BOARD.jpg`, `LANDMARKS.md` |

All raw files stay outside the repository; about 115 MB was downloaded in total.

## 2. Frame and processing

**The local frame** used by every file here: metres, **x east, y north**, origin at the **town hall** (centroid of
the GRB footprint, WGS84 50.77797 N, 3.04354 E). Heights: `z_ground` is in TAW (the Belgian datum, metres); every
other height is metres above that building's ground. The game's design frame is the same convention (x east,
y north, z up; Bevy = (x, z, −y)); phase B only adds a fixed offset.

- WGS84 → local: a tangent plane at the origin (`src/geo.py`, 111,212 m per degree of latitude and 70,442 m per
  degree of longitude at 50.78 N). The error over 3 km is below 0.05 %.
- Lambert 72 (EPSG:31370, the GRB and DHMV grid) → WGS84: Lambert conformal conic on the International 1924
  ellipsoid plus the BD72 → WGS84 7-parameter shift, implemented in numpy (`src/geo.py`).
- **Check:** GRB footprints (Lambert 72), OSM outlines (WGS84) and the orthophoto line up to well under a metre
  in the centre.

Pipeline (all Python on the raw files runs with `-I`, scripts in `src/`, raw paths passed as arguments):

1. `prep_rasters.py` resamples the DSM, DTM (1 m) and orthophoto (0.5 m) into the local frame.
2. `process.py` builds the layers:
   - **Buildings:** every GRB footprint; outside Flanders (where GRB stops), OSM outlines that have a real height in
     the DSM.
     - **Heights:** median ground under the outline (DTM); the roof is sampled on a 1 m grid inside the outline
       (DSM). `h_p50` is the median roof, `h_ridge` the 95th percentile, `h_max` the top, and `h_eave` a rough
       estimate (30th percentile of the DSM 0.8 m inside the walls).
     - **Roof colour:** the median orthophoto colour.
     - **OSM tags:** name, building kind, levels, where an OSM building overlaps.
     - **Simplification:** outlines simplified by 0.15 m.
   - **Streets:** OSM centrelines with two widths, both medians of perpendicular probes every 4 m:
     - `carriageway_m` is the paved public road (GRB *wegbaan*);
     - `facade_to_facade_m` is the street canyon between buildings.
3. `bridges.py` adds the OSM bridge outlines and bridge ways, with deck heights from the DSM.
4. `measure.py`, `compress.py`, `export_extra.py`, `make_maps.py` and `make_board.py` produce the measurements,
   the game layout, the images and the board. `blockout_prep.py` and `blockout_render.py` (Blender) produce the
   massing renders.

## 3. The area

**Update (DIRECTION_LOG 26):** you cropped the top. The play boundary on the map above is the result:
- **the edge:** the top of the new cemetery, then Hansbekestraat, Komenstraat, Duivenstraat and Molenstraat to the
  station;
- **the old cemetery:** out;
- **size:** 1.55 km², 2.39 km × 0.66 km (median width).

`PLAN.md`, section 1, has the details. The numbers below describe the phase-A outline.

The area you outlined, as I read it in phase A (dashed yellow on the map above, `data/areas.geojson`):
- **north:** the railway (line 69), from the Comines-Warneton border to just past the station;
- **south:** the canalised Leie, then the old Leie arm, which is the border, round De Balokken;
- **west:** the Parkbegraafplaats;
- **left out:** the water-treatment lobe with the round tanks (west of x ≈ −1,800, in Comines-Warneton).

| Measure | Value |
|---|---|
| Area | **1.83 km²** |
| Long axis | bearing 63° (WSW → ENE), **2.39 km** long |
| Width across the axis | 0.35–1.18 km; about **0.8 km** typical, **1.1–1.2 km** where De Balokken is included |
| Buildings | **3,249**: 1,867 GRB main buildings, 1,050 GRB annexes and sheds, and 330 OSM outlines in the Comines-Warneton strip along Komenstraat. Footprints total 30.7 ha. |
| Building heights (main) | median ridge **9.4 m**, 90th percentile 11.5 m; 13 main buildings above 15 m, plus the church |
| Streets | 58 named streets; 9.6 km residential, 4.7 km secondary/tertiary, 6.6 km service, 16 km of paths and footways |
| Landuse | 124 ha residential, 43 ha park (Balokken), 8 ha wood, 7 ha cemeteries |
| Terrain | water at **11.9 m TAW**; the town 17–19.4 m TAW (median 18.1); De Balokken 14–22 m TAW (canal-spoil hills by the Balokkenbrug) |

**Real distances (straight line):**

| From → to | Distance | At 7 m/s sprint |
|---|---:|---:|
| Town hall → church tower | 208 m | 30 s |
| Town hall → road bridge | 160 m | 23 s |
| Town hall → Steenakker | 221 m | 32 s |
| Town hall → station | 458 m | 65 s |
| Church tower → road bridge | 169 m | 24 s |
| Church tower → marina (old-arm mouth) | 376 m | 54 s |
| Church tower → tobacco museum | 523 m | 75 s |
| Church tower → station | 640 m | 91 s |
| Tobacco museum → Parkbegraafplaats | 810 m | 116 s |
| Road bridge → museum footbridge | 688 m | 98 s |
| Museum footbridge → Balokkenbrug | 710 m | 101 s |
| Parkbegraafplaats → station (end to end) | 1,823 m | 260 s |

## 4. The landmarks, measured

| Landmark | Footprint | Heights (above its ground) | Notes |
|---|---|---|---|
| **Town hall** (Sint-Maartensplein 16) | L-shaped corner block, 973 m²; front on the square ≈ 32 m (9 + 23 m), Leiestraat side ≈ 21.5 m; wings ≈ 12 m deep round a courtyard | cornice ≈ 9.5–10 m, slate ridge 12–13 m (DSM top 13.8 m) | the square-facing front faces north-east |
| **Sint-Maartensplein** | ≈ 50 × 40 m of open paving in front of the town hall (33.8 m facade to facade across it) | – | small fountain basin, setts |
| **Sint-Medarduskerk** | 78 × 45 m, long axis bearing 72° (west tower → east apse), 2,218 m² | west tower ≈ 9.5 m square: shaft to ≈ 42 m, then the octagonal stage and spire, DSM top **72 m** (the 1 m model clips spire tips; OSM tags 86 m); nave ridge ≈ 25 m; aisles and chapels 10–16 m | the apse faces the bridgehead (Vrijdagmarkt) |
| **Steenakker** | open square ≈ 100 × 60 m (OSM pedestrian area 3,480 m²) | surrounding houses 9–14 m; one small tower ≈ 24 m (DSM) on the north side | the big open square of the centre |
| **Road bridge** (Brug van Wervik) | outline 73.5 × 18 m, over 48.5 m of water | deck ≈ 17.2–17.5 m TAW, ≈ 5.5 m above the water | current bridge: white girders, two leaning masts at the south end (2023–2026 street pictures) |
| **Station** | building 23 × 7 m; 2 platforms 218 m long | eave 4.8 m, ridge 7.8 m | 2 tracks, overhead catenary |
| **Tobacco museum + Briekenmolen** | museum hall ≈ 63 × 42 m (complex); mill on a round walled base ≈ 20 m across | mill ≈ 20 m to the sail tips (DSM) | next to the museum footbridge |
| **Museum footbridge** | 138 × 4.6 m incl. ramps | deck ≈ 20 m TAW, **≈ 8 m above the water** | |
| **Balokkenbrug** | 131 × 16.5 m incl. earth ramps | deck ≈ 22 m TAW, **≈ 10 m above the water** | |
| **Leie** (canal) | **48.5 m** wide at the road bridge, 54.5 m at the museum footbridge, 56.5 m at the Balokkenbrug, 60.5 m by Leiekaai | quays 2.5–4 m above the water in the centre, 6.5 m at the museum; sloping riprap banks | too wide to jetpack across (a hop covers 20–28 m) |

**Street widths** (medians; road = paved public road from GRB, canyon = facade to facade):

| Street | Road | Canyon | Character |
|---|---:|---:|---|
| Nieuwstraat | 6.8 | 6.8 | narrow old lane |
| Magdalenastraat, Duivenstraat, Leiestraat | 9.1–9.8 | 9.2–9.6 | old centre streets, terraces on the pavement line |
| Molenstraat, Speiestraat | 9.8 | 8.9–12.2 | old streets to the station and the east |
| Komenstraat, Ten Brielenlaan | 12.5–13.8 | 12.8–14.2 | the north through roads |
| Kasteelstraat, Koestraat | 10.6–11.0 | 16.8–22.2 | 19th–20th century, small front yards |
| Hansbekestraat, Westmolenstraat, Stationsstraat | 12.5–16.5 | 25.5–26.5 | post-war, front gardens |

For comparison, the WERVIK (TEST) block uses a 12.4 m facade-to-facade main street and the kit's 0.675 m module
(houses 4.05 or 6.075 m wide, 3.30 + 3.00 m storeys). The real old-centre streets are narrower (9–10 m), and the
real terraced plots are 5–7 m wide, which the kit's two widths cover.

## 5. The layers (`data/`)

All GeoJSON is in the local frame (metres), not WGS84; each file's `frame` member holds the origin and the
conversion. Coordinates are rounded to 0.1 m.

| File | Content | Key properties |
|---|---|---|
| `buildings.geojson` | 4,559 footprints, 3,249 of them in the study area (the rest is backdrop within 220 m) | `source` (GRB/OSM), `grb_type`, `area_m2`, `in_study`, `z_ground` (TAW), `h_eave`, `h_p50`, `h_ridge`, `h_max`, `roof_rgb`, `centroid`, `osm_*`, `grb_surveyed`, `height_note` |
| `streets.geojson` | 847 OSM highway centrelines and pedestrian areas | `highway`, `name`, `ref`, `surface`, `oneway`, `bridge`, `length_m`, `carriageway_m`, `facade_to_facade_m`, `osm_width` |
| `water.geojson` | the Leie, the old arm, ponds (polygons) and waterways (lines) | `kind`, `name`, `waterway` |
| `rail.geojson` | the railway and the two platforms | `railway`, `ref` |
| `landuse.geojson` | 191 landuse, leisure and natural polygons | `kind`, `name`, `area_m2` |
| `bridges.geojson` | bridge outlines and bridge ways | `length_m`, `width_m`, `deck_dsm_p50_taw`, `deck_dsm_taw` |
| `landmarks.geojson` | the 25 named points used in the plan | `name`, `lat`, `lon`, `game_xy` |
| `areas.geojson` | the phase-A study-area outline, the play boundary after the user's crop (DIRECTION_LOG 26), and the edge-road centrelines | `kind`, `name`, `boundary_offset_m` |
| `dtm_4m.png` + `.json` | 16-bit terrain heights, 4 m grid, 603 × 385 px over x −1850..560, y −980..560 | decode in the JSON |
| `measure.json` | the numbers quoted above | |

`game_layout/` holds the game layout. Since the user's answer it is the real town at 1:1, with the top cropped
and no cut bands:
- `play_boundary.geojson`: the play polygon;
- `crop_measure.json`: its area, length, width and building counts;
- `stats.json`: the axis, the counts and every landmark's position;
- `travel.json`: sprint times between POIs and from spawns to extracts.

## 6. Caveats

- **DHMV II is older than the river works.** The lidar was flown in 2013–2015. Since then:
  - the Leie was widened (the 2015–2020 Seine-Schelde works);
  - the road bridge was rebuilt;
  - new apartment blocks went up on the quays.

  356 footprints in the study area were surveyed after mid-2015 and have almost no height in the DSM. They carry a
  `height_note`; use the photos and GRB for them. The DSM at the road bridge shows the works, not the deck.
- **The spire tip** is clipped by the 1 m DSM (72 m). The true top is higher; OSM tags 86 m.
- **`h_eave` is rough** where a GRB footprint includes a low rear extension. `h_p50` and `h_ridge` are the
  reliable numbers.
- **Outside Flanders** the building outlines are OSM (Walloon and French cadastre imports), so they have no GRB
  type.
- **Names:** the town-hall square is **Sint-Maartensplein**. Wervik has no square signed "Grote Markt"; the big
  open square is **Steenakker**, and the church's bridgehead is the **Vrijdagmarkt**. The plan treats
  Sint-Maartensplein, Steenakker and the Vrijdagmarkt together as "the market".

## 7. Rebuild

```bash
S=<scratch>; R=$S/wervik_raw; W=$S/wervik_work; SRC=art/briefs/wervik_full/src
python -I $SRC/fetch_osm.py $R/osm/wervik_osm.json 50.765 3.000 50.800 3.075
python -I $SRC/fetch_grb_all.py $R 54500,162800,57260,164580 GRB:GBG GRB:ADP GRB:WBN GRB:TRN GRB:WTZ GRB:SBN GRB:KNW GRB:GBA GRB:WGO GRB:Wegsegment
python -I $SRC/fetch.py "https://geo.api.vlaanderen.be/DHMV/wcs?service=WCS&version=2.0.1&request=GetCoverage&CoverageId=DHMVII_DTM_1m&format=image/tiff&subset=x(54500,57260)&subset=y(162800,164580)" $R/dhmv/dtm_1m.tif
python -I $SRC/wcs_extract.py $R/dhmv/dtm_1m.tif $R/dhmv/dtm_1m_clean.tif          # and the same for DHMVII_DSM_1m
python -I $SRC/fetch_ortho.py https://geo.api.vlaanderen.be/OMWRGBMRVL/wms Ortho 54500 162800 57260 164580 0.5 $R/ortho/omw_0p5m.jpg $R/downloads.tsv
python -I $SRC/prep_rasters.py $R $W
python -I $SRC/process.py $R $W $W/data
python -I $SRC/bridges.py $R $W $W/data
python -I $SRC/measure.py $W $W/data
python -I $SRC/compress.py $W/data $W/game
python -I $SRC/export_extra.py $W/data $W/game
python -I $SRC/crop_measure.py $W/data $W/crop_measure.json
python -I $SRC/make_maps.py $W $W/data $W/game $W/images
```
