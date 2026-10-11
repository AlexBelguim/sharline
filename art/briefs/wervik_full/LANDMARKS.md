# Wervik full map: landmarks (phase A)

![reference board](REFERENCE_BOARD.jpg)

One section per landmark. Each section covers the photos, what makes the place recognisable, and how our kit
simplifies it.
- **Photos:** the numbers are the badges on `REFERENCE_BOARD.jpg`; author and licence for each are in
  `CREDITS.md`.
- **Measurements:** from GRB footprints and the DHMV II surface model (`DATA.md`, section 4).
- **The kit:** the Wervik town kit in `assets/maps/wervik/kit/` (0.675 m module, 4.05 / 6.075 m houses, 3.30 + 3.00 m
  storeys, the `wv_*` families).

The goal from the brief is that players from Wervik can tell where they are. It is not a mirror, so each landmark
lists:
- what must be right: silhouette, proportions, position;
- what can go: detail, real signage.

All signage, shop names, coats of arms and flags are original or generic. No real brands, logos or the town's arms.

Local coordinates are metres from the town hall (x east, y north).

**In-game callouts are English only** (DIRECTION_LOG 26):
- the squares: Town Hall Square, Market Square, Church Square;
- the rest: Border Bridge, Station, Tobacco Museum & Windmill, Marina, Nature Park, West Cemetery.

The real names below are references only.

---

## 1. Town hall (Stadhuis) — Sint-Maartensplein 16

**Photos:** 1 (the front), 2–4 (the square's other sides).

**What it is.** A long, white-painted classicist block on the south-west side of Sint-Maartensplein, with a
three-storey corner wing on Leiestraat. Behind it, wings close a courtyard.

**Recognisable by:**
- **The long white front.** It has two tall storeys of evenly spaced sash windows (about 13 bays) and a central
  doorway with a small balcony above. A medallion sits in the front.
- **The slate roof.** It is dark, hipped and unbroken, about 12–13 m at the ridge over a 9.5–10 m cornice.
- **The corner wing.** It is one storey taller, and it turns the corner into Leiestraat.
- **The setting.** It faces north-east onto the small square, with a low fountain basin in front, and iron bollards
  hung with chains.

**Measured:**
- an L-shaped footprint of 973 m²;
- about 32 m on the square, about 21.5 m on Leiestraat, wings about 12 m deep;
- DSM top 13.8 m.

The town hall's long front is the backdrop of the hot zone. Players arriving from Steenakker or the church see it
end-on first.

**In our kit.** A bespoke "civic" set on the kit grid, not terraced-house pieces:
- **Bays:** 4G (2.70 m) wide.
- **Storeys:** 4.2 m (56 courses), so the windows read taller than the houses around.
- **Walls:** `wv_render_smooth` or `wv_brick_painted_white`, with a `wv_stone_plinth` base and `wv_bluestone`
  sills and quoins.
- **Joinery:** cream sashes (`wv_wood_paint_cream`) and a bottle-green double door.
- **Roof:** a hipped `wv_roof_slate` with a few small dormers, and a plain cornice.
- **Medallion:** an original emblem instead of the town arms.
- **Flagpoles:** carry neutral banners.

*Abandoned touches:* a cracked ground-floor window boarded with `wv_wood_boarding`, a toppled flagpole, paper
drifts in the doorway, and the basin dry with leaves.

## 2. Sint-Medarduskerk

**Photos:** 5 (the west tower), 6 (the apse), 7 (from Leiestraat), 8 (the chevet with the houses), and also 14,
18, 19 and 21 for the skyline.

**What it is.** A large Gothic hall church in pale grey stone, 78 × 45 m, with its long axis at a 72° bearing. It
has a west tower, and its big polygonal apse faces the bridgehead (Vrijdagmarkt).

**Recognisable by:**
- **The tower and spire.** This is the town's skyline from every direction (photos 14, 18, 19):
  - a square shaft of about 9.5 m with stepped buttresses, to about 42 m;
  - four corner pinnacles;
  - a short octagonal stage;
  - a slim stone spire. The DSM top is 72 m, but it clips the tip; OSM tags 86 m.
- **The steep slate roofs.** The nave ridge is about 25 m, over lower aisles and chapels at 10–16 m.
- **The apse.** It is a rounded, many-sided east end with flying buttresses and pinnacles, seen from the bridge and
  from Leiestraat.
- **The colour.** It is pale weathered stone among red-brick terraces.

**In our kit.** A bespoke procedural build, not kit houses. It needs one new stone family, `wv_stone_church`:
pale grey limestone ashlar, rain-stained, with lichen at the foot.
- **Structure:**
  - **tower:** a square shaft with buttresses, corner pinnacles and an octagonal stage;
  - **spire:** a smooth octagonal cone with small lucarnes;
  - **body:** the nave with a clerestory, the aisles, a short transept, and the apse with an ambulatory ring.
    The flying buttresses are simple arched struts.
- **Windows:** tall pointed openings with dark glass or broken leading. Tracery is a texture, not geometry.
- **Roofs:** `wv_roof_slate` or `wv_roof_slate_moss`.
- **LOD:** one LOD0 for within about 150 m. The far LODs matter most here, because the spire is seen from the whole
  map.

The blockout renders in `images/` show these proportions next to street pictures from the same spots.

*Abandoned touches:* a slipped slate field on the north aisle, a scaffold on the tower base, a door off its
hinges, and pigeons.

## 3. The market: Sint-Maartensplein, Steenakker and the Vrijdagmarkt

**Photos:** 1–4 (Sint-Maartensplein), 9–11 (Steenakker), 7 (the Vrijdagmarkt with the church).

Wervik has **no square signed "Grote Markt"**. The centre has three linked open spaces:
- **Sint-Maartensplein:** a small square in front of the town hall, about 50 × 40 m of paving (34 m facade to
  facade across it). It has setts, a fountain basin and bollards.
- **Steenakker:** about 220 m north, up Sint-Maartensplein street, the big open square (about 100 × 60 m). It is
  grey setts with sand-coloured gravel beds, young trees and bollards. On the north side stand a **yellow-brick
  neo-Gothic chapel with a slim bell turret** (photo 9) and **red-brick stepped gables** (photo 10).
- **Vrijdagmarkt:** the bridgehead at the church's apse, where Leiestraat, Brugstraat and Sint-Medardusstraat meet
  the road bridge. It has a lawn panel and parking south of the church.

**Recognisable by:**
- the three spaces in this order (church → Leiestraat → town hall → Steenakker);
- the narrow 9–10 m streets between them (Leiestraat, Ooievaarsstraat, Nieuwstraat);
- the church spire visible from all three.

**In our kit.** This is where the kit is already strongest:
- **Paving:** `wv_market_slabs` with the border band on the squares, `wv_setts_fan` and `wv_setts_rows` in the
  streets, and `wv_kerb_granite` and `wv_gutter_channel`.
- **Street furniture:** `bollard_iron` with chains (a new small prop), `lamp_post`, `bench` and `planter`.
- **Houses round the squares:** terraced kit houses with shopfronts (`shop_front_4/6`, awnings, projecting signs
  with original names).
- **Steenakker:** a new gravel family, `wv_gravel_sand`, for the beds.
- **The chapel:** a small bespoke building in `wv_brick_yellow_flemish` with a bell turret.
- **The stepped gables:** the kit's `gable_stepped_4/6`.

*Abandoned touches:* market stalls left standing on Steenakker, a burnt-out car on the square, cafe chairs stacked
and chained.

## 4. The bridges

### Road bridge (Brug van Wervik)

**Photos:** 12 (looking south, at the masts), 13 (looking north-west: the church tower straight ahead-left), 14.

**Today's bridge**, from the 2023–2026 street pictures:
- a white steel road bridge, 74 m × 18 m (two lanes plus cycle paths), over 48.5 m of water;
- white box girders as parapets;
- **two slim white leaning masts with stays at the south (France) end**;
- the deck about 5.5 m above the water.

The white concrete arch in the 2005 photos was replaced during the 2015–2020 river works. It leads to Wervicq-Sud
(France).

**Recognisable by:**
- the masts and white girders;
- **the view from the deck to the church tower over the north quay**: the town's best-known view.

**In our kit:**
- **structure:** a bespoke procedural bridge, with steel deck boxes, two masts with stays, an asphalt deck
  (`wv_asphalt_worn`) and steel railings;
- **material:** a new `wv_steel_painted_white`, the `wv_iron_painted` recipe in off-white with rust bleed;
- **cover on the deck:** stalled and wrecked vehicles, a toppled barrier and a customs booth;
- **south end:** the **Border Post** extract (`PLAN.md`).

### Footbridges to De Balokken

**Photos:** 26 (the view from the footbridge towards the church) and 27 (a long footbridge).

The two footbridges:
- **Museum footbridge:** 138 m including ramps, deck about **8 m** above the water. It runs from the tobacco
  museum's park to De Balokken.
- **Balokkenbrug:** 131 m, deck about **10 m** above the water, on long earth ramps. It runs from the west quarter
  to De Balokken.

**Recognisable by:**
- **height:** both are high, slim steel decks on piers, so boats pass under;
- **ramps:** long ramps at both ends.

They are the river crossings into the quiet flank.

**In our kit:**
- **deck:** a steel plate-girder deck 3–4 m wide, with mesh railings (bullets pass through, players are clipped);
- **supports:** concrete piers;
- **approaches:** earth ramps with hedges;
- **perch:** the high deck gives a long view along the water. `PLAN.md` adds cover pieces on the decks.

### Smaller crossings

- **Old-arm footbridge:** 44 m, over the old Leie arm (the border) on the south-east of De Balokken. In the plan
  it is the X6 extract (callout "Old River Footbridge").
- **No lock walkway:** the walkway over the old-arm mouth proposed in phase A was dropped (DIRECTION_LOG 26).
  The road bridge leads only to the Border Post.

## 5. The station

**Photos:** 15 (front), 16 (platforms), 17 (the separate toilet house).

**What it is.** A **single-storey red-brick station** with a **tall hipped roof**, white-trimmed windows and doors,
a cross gable over the entrance and a small chimney. The building is 23 × 7 m; eave 4.8 m, ridge 7.8 m.
- **The toilet house:** a separate small brick building.
- **The tracks:** **two tracks and two 218 m platforms** with overhead catenary portals and low shelters.
- **The forecourt:** car parking and zigzag-roofed bike shelters.

**Recognisable by:**
- **the roof:** it is low and wide, with a big roof, so it reads as a landmark only up close;
- **the line:** the rail line is the hard north edge of the map.

**In our kit:**
- **walls:** `wv_brick_red_flemish` with `wv_wood_paint_cream` trim;
- **roof:** a bespoke hipped `wv_roof_slate` (dark);
- **structure:** a kit-scale bespoke shell with an interior (ticket hall, office, waiting room);
- **props:** platforms with edges and tactile strips, catenary portals, a shelter, and a stalled train or freight
  wagons as cover and as the timed extract.

## 6. The river front (Leiekaai, Brugstraat, Akademiestraat)

**Photos:** 18 (the classic skyline: church, turret, quays), 19 (from the south bank), 20 (the turret, Leiestraat
24), 21 (during the 2015 works).

**What it is.** The **canalised Leie**:
- **width and course:** 48–60 m wide and nearly straight;
- **banks:** sloping riprap with quays on the town side, about 3 m above the water in the centre and 6.5 m by the
  museum.

The skyline above the water is the church, plus the **slim red-brick eclectic turret with a pointed slate cap**
(Leiestraat 24), plus mixed brick blocks and new white apartment blocks on the quay.

**Recognisable by:**
- **from the south bank or a footbridge:** church plus turret plus quay;
- **from the quay:** a long, straight sightline along the water.

**In our kit:**
- **quay wall:** `wv_concrete_cast` and `wv_stone_plinth`, with an iron railing (`iron_fence_2m`);
- **banks:** a new `wv_riprap` family for the slopes;
- **the turret:** a small bespoke tower in `wv_brick_red_soot` with a slate pyramid;
- **barges:** **moored barges as cover breaks** along the water (new props);
- **apartment blocks:** simple modern shells.

*Abandoned touches:* a half-sunk barge, the quay railing torn out in places, reeds in the riprap.

## 7. The tobacco museum and the Briekenmolen

**Photos:** 22 (museum), 23–24 (the mill).

**What it is:**
- **The National Tobacco Museum:** a low, modern white box with big printed graphic panels, next to older white
  buildings. The complex is about 63 × 42 m.
- **The Briekenmolen:** stands beside it. It is a **whitewashed, tapered round tower mill on a round walled base**
  (about 3 m high, about 20 m across), with a **black cap**, **pale teal sails** and black tail struts, about 20 m
  to the sail tips (DSM).
- **Behind:** a small park slopes down to the museum footbridge.

**Recognisable by:**
- the mill silhouette, the only windmill in the area;
- the white museum box beside it, by the river.

**In our kit:**
- **the mill:** bespoke (render-white tapered tower, cap, sails, struts);
- **the museum:** a white rendered box (`wv_render_smooth`) with original abstract graphic panels in place of the
  real printed panels, glass entrance;
- **the park:** gravel paths and planters.

*Abandoned touches:* one sail broken and hanging, museum glass smashed, display cases inside.

## 8. De Balokken

**Photos:** 25 (pond and reeds with a rusty steel lookout), 26 (the river from the footbridge), 27 (footbridge and
tree-lined path), 28 (the nature-park sign).

**What it is.** A 40 ha nature and recreation park between the canal and the **old Leie arm**, which is the
French border:
- **meadows on canal-spoil hills:** up to about 8 m above the water;
- **water:** ponds and reed beds, wet woods, and the bird hide;
- **paths:** gravel paths;
- **the east end:** a marina at the old-arm mouth with a campervan site and a cafe;
- **the lookout:** a **rusty steel lookout "nest"** made of crossed beams (photo 25).

**Recognisable by:**
- the green open hills after the brick town;
- the two high footbridges;
- the old arm curving round the south.

**In our kit:**
- **terrain:** the DTM shapes the hills;
- **vegetation:** the extraction map's tree and shrub kit, with reed cards by the water;
- **paths:** gravel paths (`wv_gravel_sand`);
- **the lookout:** a bespoke corten lattice tower, platform at about 6 m;
- **the bird hide:** a timber hut;
- **the marina:** pontoons and a few boats;
- **the campervan site:** abandoned campers as loot spots;
- **signs:** original nature-park signs.

This is the **quiet flank** in the plan, with long sightlines across the meadows and cover in the woods and reeds.

---

## Summary: what must be right, what can go

| Must be right (recognition) | Can be simplified or invented |
|---|---|
| Church tower and spire profile, and its position by the bridgehead | Window tracery, sculpture, interior detail |
| Town hall: long white front, slate hip roof, corner wing, on the small square | Exact bay count, the courtyard wings |
| The order church → Leiestraat → town hall → Steenakker, with narrow 9–10 m streets | Which house is where; shop names (all original) |
| The road bridge's white masts, and the view to the tower from the deck | Deck furniture, lane markings |
| The straight canal with quays and riprap; the turret on the skyline | Quay details, the exact apartment blocks |
| The two high footbridges and the green hills of Balokken | Path layout, pond shapes |
| The station: low brick building with a big roof, 2 tracks, platforms | Its interior, the bike shelters |
| The mill next to the white museum box | Museum exhibits, the park's planting |
