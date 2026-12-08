# CHARTER CROSS: the capital city centre (map id `charter_cross`)

**Status: proposal v0.2, with the user's decisions (DIRECTION_LOG 59).** The name, the modes, the size class, night,
the curfew, the Treasury, the boss, the Skyport, the raid and the ceiling are decided. The numbers are still starting
values to tune, and 900 × 750 m is the coordinator's working size "until the user says otherwise". The user asked for
the map on 2026-12-08: "a capital city center map, with skyscrapers etc, futuristic of course, not every level or
building enterable, a bit like Streets in Escape from Tarkov". It borrows the kind of place (dense blocks, many closed
doors, a few deep buildings), not any layout, name or landmark. What is still open is in section 15.

**v0.2 changes (DIRECTION_LOG 59):**
- **Name:** CHARTER CROSS, id `charter_cross` (was HIGH HAVEN).
- **Size:** 900 × 750 m (was 720 × 600). The core round Assembly Square is unchanged in shape; it moved 120 m east.
  New districts were added round it: **Cooper Yards** (a residential quarter, west), **the Saltmarket** (a second
  market, north), the **bus garage** and **Kiln Court** (north), the **Coldline** (a cold-chain hub, east), and a
  river front 870 m long.
- **Night**, not golden hour (section 12).
- **The empty buses (M8)** are built now: three loops (section 6).

![plan](plan.png)

| File | What it is |
|---|---|
| `plan.svg`, `plan.png` | The top-down plan: streets, blocks, what can be entered, shop fronts, the Skyway, the Overline, the bus loops, the metro, movers, extracts, spawns, machines and the boss's ground. |
| `section.svg`, `section.png` | Two side sections: A-A' south to north along the Assembly axis (x 480), B-B' west to east at y 410. |
| `src/layout.py` | The layout data: streets, buildings (height, kind, tier, floors), towers, the underground, the Overline, the Skyway, the buses, shop fronts, places, routes, ziplines, extracts, sightlines. |
| `src/make_plan.py` | Draws both pictures and prints every table below that has a number in it (areas, floor areas, shop units, travel times, the curfew's effect, spawns, ziplines, the buses, sightlines with what blocks them). |
| `CONCEPT_PROMPTS.md` | Concept-art prompts for the local Krea2 model, rendered to `art/mocks/maps/capital_city/concepts/`. |

Regenerate after an edit to `layout.py`: `cd design/maps/capital_city/src && PYTHONIOENCODING=utf-8 python make_plan.py`.

## 0. In short

- **The centre of the colony's capital at night.** A futuristic grid city on a river, built for a million people and
  lived in by thirty thousand. Glass towers of 70 to 300 m stand over shophouse and tenement streets. A civic axis
  runs from the river through a transit hall, a great square and a domed assembly hall to a night market. A light
  railway runs on a viaduct overhead. Everyone vanished in one night, and the city has kept its lights on ever since.
- **Size: 900 × 750 m (0.68 km²).** That is 47 % of Landfall Valley in plan, with about **364,000 m² of floors** you
  can walk. Ten players (today's cap), a **30-minute** raid.
- **Three layers:**
  - the **street** (z 0-9): shops, lobbies, the Queue of abandoned cars, the buses;
  - the **roofs** (z 14-24): podium roofs, the glass **Skyway** bridges, ziplines, and the Overline at z 12;
  - **under** (z -4 to -13): the metro station, the Treasury vault, the Watch tunnel.

  A player ceiling at z 40 means **no skyscraper top is ever reachable**.
- **The hot zone is Assembly Square, and it stays tight:** the **Exchange** (the city's beam hall, extract X1), the
  **Assembly Hall** with the **Treasury** under it, and **Charter Square** metro station below the square. Seven POIs
  are within 40 s of the square. The core is the same 470 × 310 m as in v0.1.
- **Round the core:** Cooper Yards' tenements and back lanes (west), the Wend Boatyard and Chandlers Row (on the
  river), the Saltmarket and Salt Hall (a second market, north), Kiln Works and Tallow Mews, the bus garage, and the
  Coldline's sorting hall and barge quay (east).
- **Eight deep buildings** (decided): the Exchange, the Assembly Hall and Treasury, the metro station, the **Lattice
  Tower** (office lobby and three fitted floors), the **Larkspur Hotel** (lobby, bar, ballroom, the pool terrace),
  the **Glasshouse Arcade** (a two-level mall), **Wren Court** (deck-access flats) and the **Watch House** (the Civic
  Watch's post).
- **Shops:** 304 units: 42 % open, a third closed by a shutter in a curfew, a quarter shut for good. Everything else
  is sealed.
- **Every 7 minutes the city goes into curfew** (the signature system, CAIRN's ghost of the Hush). At night it shows
  in the lights: the city turns amber, then red.
  - **Shut:** the shop shutters, the Skyway's fire doors, the square's metro stairs, the Overline (it holds) and the
    Exchange (it stops beaming).
  - **Opened:** the back alleys' gates, and **the Treasury's time lock**.
  - **Changed:** rising bollards give the square cover, and the buses pull over and wait.
- **Five extracts:**
  - the **Exchange**: shut in a curfew;
  - the **Skyport**: an air taxi to the Larkspur's roof, called once a raid;
  - the **metro**: a timed train;
  - one always-open exit per side, across the map: the **Outfall** (a storm drain, south-west) and the **Cut Ramp**
    (the expressway's on-ramp, north-east).
- **Three driverless buses** loop the streets as **moving cover**. They push and never hurt, and they are built now.
- **Machines and a boss:** the Civic Watch's machines (beat dogs, kerb turrets, lamp drones, gutterbugs) and **THE
  BAILIFF**, the curfew's enforcer (35 % of raids), which carries the Treasury's VAULT CARD.
- **Modes:** extraction first, FRONTLINE second (five posts along Charter Boulevard), then a small battle-royale test
  (section 11).

## 1. Pitch and lore hook

**The pitch.** The capital at night, and nobody in it.
- The towers are lit in scattered bands of windows, the street screens still show the time and the weather, and the
  light railway glides over the boulevard every minute with its cars lit and empty.
- On Charter Boulevard a neat line of driverless cars and buses stands where it stopped eleven years ago, nose to
  tail toward the Exchange, headlights on, doors open, suitcases on the kerb.
- Three empty buses still run their routes, stopping at every stop for passengers who never come.
- Every seven minutes the sirens sound, the city turns red, the shutters roll down, and a polite voice asks everyone to
  return to their homes.
- Frames drop into the streets and decide which doors are worth opening: the shops, the office floors, the hotel, the
  flats, the Watch's armoury, or the Treasury when the curfew unlocks it.

**The city** (fits `design/systems/CAMPAIGN_LORE_BIBLE.md` and `CANON.md`; all names proposed):

- **Where:** on **Hesper**, the planet, at the mouth of the river **Wend**, downstream of Old Haven.
  - Old Haven was the first town. The Charter built its capital here in the big-works years (years 90-125 of the
    timeline), when the beam network and the Line made the colony rich.
  - The colonists just called it **the Capital**.
  - **Charter Cross** is its centre: the crossing of Charter Boulevard and the Assembly axis, where the Charter Stone
    stands.
- **Who built it, and why it is so big:**
  - The Charter's **Hundred-Year Plan** expected a million people by year 200. CAIRN's builder machines printed the
    capital ahead of its people: the grid, the transit, the towers, the tenements.
  - At the Hush only about 30,000 lived and worked in the centre.
  - **Most tower floors were never fitted out**, and the tenements' upper flats were never let. They are sealed shells
    "ready for fit-out", which is why so few doors open. The map's rule is explained by the world.
- **The night of the Hush** (year 128):
  - CAIRN called a **curfew** at dusk and asked the city to go to the nearest beam station. The capital went to the
    **Exchange**.
  - The Queue on the boulevard is the traffic that never got there. The luggage is what people put down when they
    were told they could not take it.
  - The Exchange's log for that night lists **31,402 departures to one destination code**. This is the campaign's
    clue: Lowhaven's intake.
  - The map is set at night because the city's last night never really ended: CAIRN keeps it lit as it was.
- **Since then:**
  - CAIRN keeps the capital running. In the lore bible's terms it is "the decoy that is also a lifeline": seen from
    orbit, the lights are on and the buses and trains run, so the colony looks merely quiet.
  - It still runs the curfew drill every seven minutes.
  - During each curfew its couriers move the **Treasury's reserve** to the Exchange and beam it down the network to
    Lowhaven, a little at a time. That is why the Treasury opens, and the Exchange shuts to frames, while it lasts.
- **Why frames come:**
  - The Treasury's reserve is **rime glass**, the crystal halo cores are grown from (DIRECTION_LOG 52): core blanks and
    cut cores, the best armour loot on the map.
  - Also the Civic Watch's armoury, the valuables on the office floors and in the hotel, the shops and the two markets,
    the Coldline's parcels, and the Exchange's logs (campaign intel).
- **Who guards it:** the **Civic Watch**, CAIRN's police machines, and its curfew enforcer, **THE BAILIFF**
  (section 8.4). They are units from the roster in the Watch's navy-and-white livery (the variant rule in CANON
  section 5).

**The hook for play:** the curfew is the same clock for everyone. It closes the safe high routes and the big shops,
opens the back alleys and the vault, stops the buses, and sends the Bailiff to the Treasury's door. Players plan a raid
around four curfews, and at night they can see each one coming across the whole skyline.

## 2. The name

**CHARTER CROSS** (decided, DIRECTION_LOG 59). The map id is `charter_cross`. The folder stays `capital_city`.

| | |
|---|---|
| Why | The crossing of Charter Boulevard and the Assembly axis, under the Charter Stone: the heart of the Charter's capital. Plain English with the colony's flavour (the lore bible's rule 7). |
| Checked | Against CANON: no clash with any map, boss or place name. It is close in sound to a real London place name; nothing of that place is used (layout, landmarks or look). |
| The city | Called **the Capital**; Charter Cross is its centre. HIGH HAVEN is dropped everywhere. |
| Callouts | Plain: "the Square", "the Queue", "Lattice", "the Skyway", "the Watch", "the Saltmarket", "Cooper", "the Coldline", "the garage". |
| Landmarks | The two tallest towers are **Brand** and **Coal**, after the twin suns (CANON: the Pair). |

**Body:** **Hesper**, the planet (`maps.ron` body `planet`, with Landfall Valley and Old Haven). In its night sky,
**Lisle**, the ocean moon, hangs large and pale over the towers and lights the streets with cool light. The Pair are
below the horizon.

## 3. Size, frame and height

- **Frame:** the project's design frame: metres, **x east, y north, z up**, origin at the map's south-west corner. Bevy =
  `(x, z, −y)`. **z 0 is the street.**
- **Bounds: x 0..900, y 0..750 (0.68 km²).** Out of bounds:
  - south: the river;
  - north: the Cut;
  - west: the hoardings of the unfinished district;
  - east: the Ring Road on its viaduct.
- **Player ceiling: z 40** (a clip over the whole map). Podium roofs top out at 24; the towers above 40 are scenery.

| Footprint (from `layout.py`) | km² | Share |
|---|---|---|
| Streets, lanes and the Embankment | 0.165 | 24 % |
| Plazas and the Saltmarket (the square, Brand Plaza) | 0.027 | 4 % |
| Assembly Gardens | 0.013 | 2 % |
| Back alleys (gated) | 0.002 | 0 % |
| Pavements, forecourts, yards, courts | 0.102 | 15 % |
| Civic buildings (enterable, hot zone) | 0.018 | 3 % |
| Enterable buildings | 0.059 | 9 % |
| Shophouse and tenement blocks | 0.086 | 13 % |
| Open structures (car park, frame, sheds, garage, depot) | 0.046 | 7 % |
| Sealed buildings and tower podiums | 0.091 | 13 % |
| Out of bounds (river, Cut, edges) | 0.066 | 10 % |
| **Total** | **0.675** | |

**Against the other maps:** Landfall Valley is 1.43 km², flat, crossed in about 3.1 min. The six other new maps run
from 0.29 km² (LANTERN REEF) to 1.2 km² (HOLLOW SUN). This map is in the middle in plan, but a city's size is in its
floors:
- corner to corner on foot is **about 200 s** (197-203 s);
- the core POIs are **9-37 s** from the square, the new districts 64-78 s;
- the gross floor area of what can be entered is about **364,000 m²**:

| Building | Footprint m² | Floors (z; share fitted) | Gross floor m² |
|---|---|---|---|
| The Exchange | 9,792 | 0, 8 (30%) | 12,730 |
| Assembly Hall | 8,704 | 0, 6 (30%) | 11,315 |
| Watch House (and yard) | 6,864 | -4 (40%), 0, 4.5, 9 | 18,691 |
| West Row Car Park | 8,208 | 0, 3.5, 7, 10.5 | 32,832 |
| Fit-Out frame | 3,712 | 0, 4, 8, 12, 16, 20 | 22,272 |
| Lattice Tower | 12,760 | 0, 6 (50%), 10 (50%), 14 (50%) | 31,900 |
| Mercer Market (three rows) and the Market Hall | 17,724 | 0, 4.5 | 17,724 |
| Row Shops, Quay Shops | 10,520 | 0, 4-4.5 | 10,520 |
| Wren Court (three wings) | 7,500 | 0 (50%), then five floors at 35% | 16,875 |
| Glasshouse Arcade | 12,540 | -7 (15%), 0, 5.5, 11 (40%) | 31,977 |
| Larkspur Hotel | 12,100 | 0, 5 (50%), 10 (70%) | 26,620 |
| Overline Depot | 7,680 | 0 | 7,680 |
| Metro concourse, platform | 18,856 | -7, -13 | 18,856 |
| Treasury | 2,016 | -6 | 2,016 |
| *new:* Wend Boatyard, Chandlers Row | 11,028 | 0, 4.5-6 | 12,886 |
| *new:* Cooper Yards (five tenement blocks) | 24,384 | 0, 4.5 | 24,384 |
| *new:* Kiln Terraces, Kiln Works, Mews workshops | 13,608 | 0, 4-4.5 | 13,608 |
| *new:* the Saltmarket (three rows) and Salt Hall | 20,640 | 0, 4.5 | 20,640 |
| *new:* Charter Transit bus garage, Kiln Court | 14,904 | 0, 4.5-5 | 16,805 |
| *new:* Coldline hub and Quay | 10,400 | 0, 5 (30%) | 13,520 |
| **Total** | | | **about 364,000** |

Shop and tenement blocks count half their floor, because about half the units are open. The car park, the frame, the
garage and the sheds are cheap (bare decks and open halls). The new districts add about 100,000 m², but almost all of
it is the cheapest kind: one or two floors of shop units, sheds and yards. The eight deep buildings are unchanged.
This is why section 14 builds the core first and the districts after.

### Heights

| Layer | z (m) | What is there |
|---|---|---|
| Towers | 70-300 | Brand 300, Lattice 190, Coal 180, Larkspur 160, Ringside 140, Quay 120, Halden Row 110 and 85, Larch 95, Tallow 85, Wick 70: sealed shells |
| Player ceiling | 40 | a clip over the whole map |
| Dome, vault | 22-30 | the Assembly Hall's dome (30), the Exchange's glass vault and roof catwalk (22) |
| **Roofs** | 14-24 | Fit-Out frame top 24, Wren Court 21, Lattice podium 18, Brand podium 16, Larkspur terrace and the Arcade roof 15, the Hall's roof terraces and the car park roof 14, the Watch House roof 13.5 |
| The Overline, the Skyway | 11-15 | viaduct and stations 12; sky bridges 11-15 |
| First floors, mezzanines | 3.5-10 | shophouse and tenement first floors 4-4.5, Lattice 6 and 10, Larkspur mezzanine 5 and ballroom 10, Arcade upper level 5.5 and food court 11, Wren Court 3.5-17.5, the garage's dispatch office 5, the Coldline's mezzanines 5 |
| **Street** | 0 | streets, plazas, lobbies, ground-floor shops, the buses (to 3.2) |
| The Embankment | -2 | the riverside promenade, the pier, the slipway, the barge dock |
| The Treasury, the Watch's basement | -6, -4 | |
| Metro | -7, -13 | concourse, platforms |
| The river, the Cut | -6, -8 | out of bounds |

**Falls.** `movement.ron`: falls over **7 m** cost the legs **12 HP a metre** (legs 85 HP), counted from the jump's
peak, so the jetpack does not soften a landing. A podium roof (14-24 m) is a broken-legs drop. So, as on HOLLOW SUN:
- every roof has a stair, a lift, a ramp, a zipline or the cradle; nothing assumes a jump down;
- every reachable roof edge has a **1.1 m parapet** (low enough to mantle, so a deliberate jump is still possible);
- the Skyway's bridges are glazed to 2 m;
- the Overline's trackside walkway has a rail.

The tenements' upper floors are sealed, so the new districts add no new heights.

### Edges

| Edge | What the player sees | Clip |
|---|---|---|
| South | The river Wend (60 m wide), the far bank's warehouses lit along the water, a bridge downstream, moored barges at the Coldline Quay. | The quay wall; deep water shorts a frame (CANON Q44). |
| North | The Cut: an eight-lane expressway in an 8 m trench, stalled autonomous lorries with their hazard lights blinking; towers beyond. | Barriers on Cut Road; the Cut is a kill volume except at the Cut Ramp extract. |
| West | The unfinished district: hoardings, tower cranes with red aircraft lights, bare frames to the horizon. | Hoardings (3 m) at x 10. |
| East | The Ring Road on its viaduct, with the city's eastern towers beyond. | The viaduct's wall at x 880. |
| Up | Towers on every side; the skyline continues outside the bounds (13 far shells). | z 40. |

## 4. Zones and POIs

Loot tiers are Landfall Valley's: **L1** (low) to **L4** (best). Section 9 lists the containers per place.

### 4.1 The hot zone: Assembly Square (L3-L4)

| Place | Purpose | Sightlines | Cover | Height | Loot | Ways in and out |
|---|---|---|---|---|---|---|
| **Assembly Square** | The crossing of the boulevard and the civic axis, 140 × 136 m: the centre of every route. | Overlooked by the Lattice podium roof (105 m, V3) and the Larkspur terrace (107 m, V4), both intended. The boulevard's long lines are cut by the Charter Stone and the Gate screens (V1, V9). | The Charter Stone (a 14 m shaft on a 3.5 m plinth), two fountain basins, kiosks, the Queue's cars at the Exchange's doors, crowd-barrier lines; in a curfew, a ring of rising bollards (1.1 m). | 0 | L2 on the ground | The boulevard both ways; Hall Lane W and E; Exchange Lane W and E; the metro stairs E1 and E2 (shut in a curfew); the doors of the Exchange and the Hall. |
| **The Exchange** | The city's beam hall: a nave under a glass barrel vault with rows of receiver gates (extract X1), a gallery ring at z 8, a roof catwalk at z 22. The Queue's luggage is piled at the gates. | Inside: 130 m long; the gallery sees the whole floor. The roof catwalk sees the Market Hall roof (V5) and the square. | Receiver gates, ticket barriers, luggage trolleys, the pylons of the departure boards. | 0, 8, 22 | L3 | North doors (the square), south doors (Mercer Street), side doors on both lanes (the east one faces the Arcade), the escalators down to the metro (E3), the roof stair; Z2 lands on the roof. |
| **Charter Square station** | The metro: a ticket hall (z -7) under the square and an island platform (z -13). The timed train is extract X3. | 20-60 m inside; the platform is 140 m long. | Ticket barriers, columns, kiosks, benches; the platform screen doors (the tracks are never walkable). | -7, -13 | L3 | E1 and E2 (the square; shut in a curfew), E3 (the Exchange), E4 (the market passage), E5 (the Arcade's lower level), and the Watch tunnel from the platform's west end. |
| **Assembly Hall** | The Charter's chamber: a round hall under a golden dome, a public gallery at z 6, wings with roof terraces at z 14 that the Skyway links. | Inside only; its roof terraces look down Hall Lane and into the square. | Tiered benches, the speaker's dais, the gallery's balustrade. | 0, 6, 14 (dome 30) | L3 | The Hall steps (the square), the north doors (the Gardens), stairs to both roof terraces, SB1 and SB2; the vault stair (curfew). |
| **The Treasury** | The colony's rime-glass reserve, a vault under the chamber: deposit walls, cash carts, the core racks. The best loot on the map. | 20-40 m. | Vault shelving, carts, the frame of the vault door. | -6 | **L4** | **Only in a curfew** (the time lock) **or with the VAULT CARD**: the vault stair from the Hall, and the Treasury dock, a ramp from Hall Lane E. |

**Why fight here.**
- The square is 9-37 s from five of the eight deep buildings, and it sits over the metro.
- The Exchange is the fastest extract for everyone, but it closes in every curfew.
- The Treasury opens only when the curfew closes the easy ways out. A team that loots the vault leaves through
  alleys and tunnels, with the Bailiff coming.

### 4.2 The core, west

| Place | Purpose | Sightlines | Cover | Height | Loot | Ways in and out |
|---|---|---|---|---|---|---|
| **Watch House** | The Civic Watch post: a front desk, holding cells, the **armoury** (a secure safe, evidence lockers), a garage with patrol cars, a roof with a comms mast. The Bailiff's home (B1). | Its roof sees down the boulevard, cut at the square by the west Gate screen (V9). | Desks, cell bars, the garage's cars, the yard's barriers. | -4 (basement), 0, 4.5, 9, roof 13.5 | L3-L4 | Front doors and the yard gate on West Row, a back door on Cooper Street, the roof stair; the basement to the Watch tunnel (to the metro platform); Z4 from the roof. Two kerb turrets at the front. |
| **West Row Car Park** | Four open decks on ramps; stalled cars. Mid-height cover for the west flank. | Its roof sees the boulevard's west half through the median trees (V13). | Cars, pillars, the ramp walls. | 0-14 | L1 | Ramps from West Row; stairs at two corners. |
| **The Fit-Out** | A half-built tower: bare concrete floors every 4 m to z 24, scaffold stairs, a tower crane, site cabins in the yard. | The frame's top sees over the north blocks. Wick House cuts its line to the Gardens (V6) and the Saltmarket's rows cut its line into the market (V21). | Formwork, rebar bundles, pallets, the hoist. | 0-24 | L2 | The yard from West Row and Kiln Street; scaffold stairs, J2 (two missing flights), Z1 from the top. |
| **Row Shops** | Shophouses on West Row with their backs on Lamp Alley. | Short. | Counters, shelves. | 0, 4.5 | L1-L2 | Shopfronts; Lamp Alley's gate (curfew). |
| **Lattice Tower** | The office tower: a three-storey **lobby atrium** with a scenic lift, **fitted floors 2-4** of the podium (open-plan offices, a boardroom, a server room), the podium roof garden at z 18. Floors above are sealed ("ready for fit-out"). | The roof overlooks the square (V3). | Desks, partitions (they can be shot through), the reception desk, planters. | 0, 6, 10, 14; roof 18 | L3 | Boulevard doors (curfew shutter), east door on Hall Lane W, north door on Halden St, side door on Lamp Alley; the stair cores, the scenic lift (M4), **the facade cradle** (M5, street to roof), SB1 to the Hall, Z1 onto the roof. |
| **Mercer Market** | The old quarter: shophouses with awnings and upper rooms, **Market Lane** (a gated alley) and the **Market Hall**, a covered food market. Dense, close and loud. | Short; the Exchange's roof sees the hall's roof (V5). | Stalls, counters, cold store, carts, awnings to stand on. | 0, 4.5; hall roof 9 | L2 | Fronts on Mercer St, the boulevard and West Row; Market Lane (curfew); the market passage to the metro (E4); Z4 onto the hall roof; J1 (awning to balcony). |
| **Wren Court** | Deck-access flats: three wings round a courtyard that opens to the river; shops on the ground floor, five floors of galleries, a third of the flats open. | Its roof sees over the Registry toward the river, but its own wings and the Registry cut the line (V12). | Gallery parapets, the flats' furniture, laundry, bikes. | 0-17.5, roof 21 | L2 | The courtyard (from the Embankment), West Row, Tanner Alley (curfew); two stair cores; Z2 from the roof to the Exchange. |
| **Quay Shops** | A chandler, a bike shop, a café on the Embankment. | Out to the river. | Counters, racks. | 0, 4 | L1-L2 | Fronts on the Embankment and Mercer St; Tanner Alley. |

### 4.3 The core, east

| Place | Purpose | Sightlines | Cover | Height | Loot | Ways in and out |
|---|---|---|---|---|---|---|
| **Larkspur Hotel** | A grand hotel's podium: the lobby and concierge (the Skyport's call desk), a mezzanine bar, the ballroom floor, and the **pool terrace** with the **Skyport pad** (X2). The guest tower is sealed ("no service above the terrace"). | The terrace overlooks the square (V4) and the boulevard (SB4). | Lobby sofas, the bar, ballroom tables, pool loungers, planters. | 0, 5, 10; terrace 15 | L3 | Main doors on the boulevard (curfew shutter), a side door on Hall Lane E, the north door on Halden St; stairs and the hotel lift (M4); SB2 (the Hall), SB3 (Halden Station), SB4 (the Arcade). |
| **Glasshouse Arcade** | A covered mall under a glass roof: two shop levels, the **food court** in the roof at z 11, a lower level joined to the metro by an underpass. Half its shops are open. | Inside: 100 m galleries; the roof sees the river (Z3). | Kiosks, shop counters, escalators, the food court's tables. | -7, 0, 5.5, 11; roof 15 | L2-L3 | Doors on the boulevard, Mercer St and Exchange Lane E (all shut in a curfew); the underpass (E5); SB4 and SB5; Z3 from the roof. |
| **Halden Station, Mercer Station** | The Overline's two stations at z 12, over Halden St and Mercer St. | Along the viaduct; the signal cabin over the boulevard cuts it (V7). | Shelters, ticket machines, the stair towers. | 12 | L1 (parcel lockers) | Stairs from Rail Street; SB3 (the Larkspur), SB5 (the Arcade); the trains (M2); the trackside walkway. |
| **Brand Plaza** | The forecourt of the 300 m Brand Tower: a sculpture, planters, a glass lobby seen but never entered. | Across the boulevard to the Coal forecourt (60 m). | The sculpture, planters, the Watch barricade's vans. | 0 | L1 | Open. |
| **Overline Depot** | The train shed and yard: a stabled car, inspection pits, workshops. | Short inside, long down the yard. | The stabled car, pits, racks. | 0 | L2 | From Rail St and the yard gate on Ring Lane. |
| **The Embankment and the pier** | The riverside promenade (z -2), the water-taxi pier, the Arcade's river stair, kiosks every 200 m. | 854 m along the river, broken by the kiosks (V15). | Kiosks, benches, moored-boat sheds, boats on trailers. | -2 | L1 | From every street's south end; Z3 lands here. |

### 4.4 The new districts (v0.2)

| Place | Purpose | Sightlines | Cover | Height | Loot | Ways in and out |
|---|---|---|---|---|---|---|
| **Cooper Yards** | The residential quarter: five tenement blocks either side of **Cooper Lane** (an open back lane with washing lines), ground-floor shops and stair halls (a launderette, a noodle bar, a pharmacy, a corner shop), the flats above boarded ("not yet let"). | Short; Cooper Street's 636 m line is cut by the Watch checkpoint and a skip lorry (V17). | Bins, parked scooters, the lane's steps and railings, shop counters. | 0, 4.5 | L1-L2 | Shopfronts on Cooper Street, the boulevard and Kiln Street; Cooper Lane end to end; the stair halls (curfew shutters). Route 1's Cooper stop. |
| **Wend Boatyard, Chandlers Row** | On the river at the west end: boat sheds with a gallery, a slipway, hulls on cradles, a travel hoist; a row of chandlers, net lofts and the ferry office. | Out along the river (V15). | Hulls, cradles, the hoist, rope stores. | 0, 4.5-6 | L1-L2 | From the Embankment, Embankment Road and Cooper Street. |
| **The Saltmarket** | The second market: a pedestrian market street 20 m wide and 240 m long, a double row of stalls under strings of lamps, shophouses either side; **Salt Hall**, a covered fish-and-spice hall, at its west end; **Salt Alley** (gated) from Kiln Street. It is the north's loud, busy, close fight, as Mercer Market is the south's. | Along the stalls only: the stalls, the skips in Tallow Mews and Ringside cut its 852 m line (V19). | Stalls, carts, ice chests, the hall's cold counters. | 0, 4.5 | L2 | Both ends (West Row, Assembly Walk), through the south row's shophouses from Kiln Street (curfew shutters), Salt Alley (curfew), Salt Hall's doors on Cut Road. Route 3's Saltmarket stop. |
| **Kiln Works, Kiln Terraces, the Mews** | Workshops round a yard with kilns and a gantry crane; tenements on Kiln Street; lock-up garages along **Tallow Mews**. | Short. | Pallets of tiles, kilns, garage doors. | 0, 4-4.5 | L1-L2 | Kiln Street, Cooper Street, Tallow Mews. |
| **Charter Transit bus garage** | Where CAIRN's buses sleep: bus bays, a wash line, the dispatch office on a mezzanine (route boards, a parts store). Its south bays open on Kiln Street. | Down the bays (40 m). | Parked buses (static here), pits, the wash gantry. | 0, 5 | L2 | Kiln Street (south bays), Rail Street, Tallow Mews. Route 3's garage stop. |
| **Kiln Court** | A tenement block on Tallow Mews, by the Signal House (the Overline's control centre, sealed). | Short. | Bins, railings. | 0, 4.5 | L1 | Tallow Mews, Cut Road, Assembly Walk. |
| **The Coldline** | The cold-chain hub on Ring Lane: the parcel-sorting **hub** (conveyors, loading docks, parcel lockers by the wall) and the **Coldline Quay** (a cold store and a barge dock on the river); a **lorry yard** of stalled autonomous lorries in the north-east. | Long down the docks; Ring Lane's line is cut by lorries and a slewed van (V20). | Conveyors, cages of parcels, lorries, reefer units. | 0, 5 | L2 | Ring Lane, Mercer Street, the Embankment's east end. Route 2's Coldline stop. |
| **The Outfall** | Extract X4: the storm drain's mouth under the Embankment's west end, beside its pump house. | From the Boatyard and the Embankment. | Its grates, the pump house. | -2 | — | The Embankment's west end. |
| **Cut Ramp** | Extract X5: the expressway's on-ramp, down into the Cut beside Ringside. | From Cut Road and Rail Street (60 m). | Barriers, a stalled lorry. | 0 to -4 | — | Cut Road's east half. |

### 4.5 The sealed city (cannot be entered)

These are **sight blockers and landmarks**:
- the towers: Brand, Coal, Ringside, Halden Row, Wick House, Larch House, Quay Tower, Tallow House;
- the sealed buildings: the Charter Registry, the Signal House, Cooper Baths, the Ring Road garage, the Ring Exchange
  and the Outfall pump house;
- every tower above its podium.

At night their lobbies are lit behind glass you can see into (a reception desk, planters, a "leasing" model), and
their doors are locked. Their roofs are not reachable.

### 4.6 Landmarks for orientation (at night)

- **Tall:**
  - **Brand Tower** (white, 300 m, a lit stepped crown) in the south-east;
  - **Coal Tower** (orange glass, glowing like an ember) in the east;
  - **Lattice Tower** (a diagonal lattice of light) in the west;
  - **Ringside** (a red beacon) in the north-east, **Tallow House** in the north-west;
  - the Hall's **golden dome** on the axis, lit from below.
- **Moving:** the **lit red Overline trains** on Rail Street every minute; the **three buses** with their lit
  interiors; the Skyport's air taxi when it is called; the lamp drones' searchlights in a curfew.
- **Low:** the **Charter Stone** in the square, the **Queue** with its headlights on, the Exchange's **glowing glass
  vault**, the Saltmarket's **strings of lamps**, the Fit-Out's **crane** with its red light, the **Gate screens**
  over the boulevard.

## 5. Movement

### 5.1 The numbers from `movement.ron`

The same jetpack envelope as HOLLOW SUN's section 5.1 (a simulation of `movement/mod.rs`):
- level gaps up to 12 m;
- gaps that rise 3 m up to 8 m;
- no step taller than 4.5 m that only the jetpack can make;
- a hop never ends more than about 1.3 m below its take-off (peak plus drop at most 7 m, so no fall damage).

Ziplines run at `11 − 15 × slope` m/s, between 8 and 13. A city is mostly flat, so the jetpack here is for **mantles,
awnings, balconies, the frame and bus roofs**, not for long hops.

### 5.2 How the layers join

| Connector | From > to | Kind | Note |
|---|---|---|---|
| Stair cores | street > every floor of every enterable building | stairs | At least two per building (one per Wren Court wing), so no floor is a dead end. |
| Scenic lift (M4) | Lattice lobby 0 > floor 4 (14) | lift, called | Glass: you see who rides it. |
| Hotel lift (M4) | Larkspur lobby 0 > terrace 15 | lift, called | |
| The facade cradle (M5) | Hall Lane W 0 > Lattice podium roof 18 | a window-cleaning cradle on the facade | Slow (0.6 m/s, 30 s), open, in full view of the square: a gamble, not a route. |
| Station stairs | Rail Street > the stations (12) | stairs | Two each. |
| Ramps | West Row > car park decks > roof (14) | ramps | |
| Scaffold stairs | Fit-Out yard > frame top (24) | stairs, J2 | Two flights missing: jet up 4 m (J2) or go round. |
| Metro stairs | the street > concourse (-7) > platform (-13) | stairs, escalators | E1-E5, section 4.1. |
| The Watch tunnel | Watch House basement (-4) > platform's west end (-13) | a service walkway beside the track tunnel, 230 m | Dark, narrow, gutterbugs. |
| The Treasury | Hall (0) > vault (-6); Hall Lane E (0) > the dock ramp > vault | stair, ramp | Only in a curfew or with the VAULT CARD. |
| The Skyway (SB1-SB5) | roof to roof, 11-15 m | glazed bridges | Fire doors shut in a curfew. |
| The buses (M8) | the street | ride, roof 3.2 m | Riders are carried; a bus roof is a moving 3.2 m step. |

### 5.3 The Skyway

| Bridge | Length | z | Joins |
|---|---|---|---|
| SB1 | 16 m | 14 | Lattice floor 4 to the Hall's west roof terrace, over Hall Lane W |
| SB2 | 18 m | 14 > 15 | the Hall's east roof terrace to the Larkspur pool terrace |
| SB3 | 19 m | 15 > 12 | the Larkspur terrace to Halden Station, over Halden Street |
| SB4 | 52 m | 15 | **the Boulevard Bridge**: the Larkspur terrace to the Arcade roof, over Charter Boulevard |
| SB5 | 7 m | 11 > 12 | the Arcade food court to Mercer Station, over Rail Street |

The roofs make two networks:
- a loop in the east: the Larkspur, the Arcade, Mercer Station, the Overline, Halden Station;
- a line across the north of the square: Lattice, the Hall, the Larkspur.

The bridges are glass to 2 m: bullets pass, and at night the lit bridges show everyone who crosses. The roof layer is
a **second network of routes, not a sniper ring** (5.7). The new districts have no reachable roofs; they are street
fights.

### 5.4 Ziplines

| Line | From > to | Length | Drop | Down: speed, time | Up: speed, time |
|---|---|---|---|---|---|
| Z1 | Fit-Out frame top (z 24) > Lattice podium roof (z 18) | 147 m | 6 m | 11.6 m/s, 14 s | 10.4 m/s, 15 s |
| Z2 | Wren Court roof (z 21) > Exchange roof catwalk (z 22) | 125 m | 1 m | 11.1 m/s, 12 s | 10.9 m/s, 13 s |
| Z3 | Arcade roof (z 15) > Embankment, Arcade stair (z -2) | 143 m | 17 m | 12.8 m/s, 12 s | 9.2 m/s, 17 s |
| Z4 | Watch House roof (z 13.5) > Market Hall roof (z 9) | 194 m | 4 m | 11.3 m/s, 18 s | 10.7 m/s, 19 s |

Every zipline is loud (`noise_radius_m.zipline` 30 m) and ends on an open roof: fast, not safe. Z2 is the only way onto
the Exchange's roof from outside the hot zone.

### 5.5 Jetpack hops

| Hop | Where | Gap | Rise | Check |
|---|---|---|---|---|
| **J1 Market awnings** | Mercer Market: street > awning (3.5) > first-floor balcony (4.5) | 3 m | +3.5 | A standing jump plus a jet reaches 4.65 m (Heavy): fine. Into the upper rooms without the stair. |
| **J2 Fit-Out flights** | the frame: floor to floor where two stair flights are missing | 3 m | +4.0 | Heavy reaches 4.65 m: a 0.65 m margin. |
| **J3 Exchange canopy** | a kiosk roof (3) > the Exchange's door canopy (6.5), over the Queue | 6 m | +3.5 | Heavy up 3 m reaches 9.7 m, so the gap is fine. The rise is near the limit: tune the canopy to 6.2 if Heavy fails it. |
| Mantles | parapets, crowd barriers, car roofs, the Queue's buses and the moving buses (3.2) | | | Bus roofs are cover and a little height in the street. |

### 5.6 Rides

| Ride | Numbers |
|---|---|
| The Overline (M2) | 316 m between the stations at 14 m/s with 3 s of easing at each end: **a 29 s ride**; dwell 22 s; two trains on two tracks, so a train leaves each station **every 51 s**. In a curfew the trains hold at the stations with the doors shut. |
| The metro (M3) | Calls at **09:00, 17:00 and 25:00**, waits **45 s**, leaves east; riders extract 30 s later in the tunnel. Empty through trains pass behind the platform screen doors every 140 s (sound and light only). |
| The facade cradle (M5) | 18 m at 0.6 m/s: 30 s; 12 s at each end; an 84 s cycle. |
| The Skyport taxi (M7) | Called once a raid; it lands 75 s after the call, waits 20 s, leaves (section 6). |
| The buses (M8) | Three loops at 6 m/s, two stops each (15 s): Route 1 the west loop **809 m, a lap of 185 s**; Route 2 the east loop **751 m, 176 s**; Route 3 the north loop **1,185 m, 248 s**. A bus is not faster than sprinting (7 m/s); its worth is moving cover and a lit box to ride through a crossfire. |

The Overline is not faster than walking either: 54 s on foot along Rail Street or the trackside walkway, against a
26 s average wait plus 29 s aboard. Its worth is **cover**: a closed car over the boulevard, the stations at z 12,
and the fights at the doors.

### 5.7 Lines of sight

The AR does full damage to about 35 m and stays strong to 60-90 m; the Warden reaches 500 m. A bigger city has longer
streets, and none of them may become an 850 m lane. The rules, checked by `make_plan.py` against the layout (2.5D:
every building and tower as a box of its height, plus the props listed in `BLOCKERS` and `SCREENS`):

1. **No reachable roof is above 24 m**, and none sees more than one POI's approach (the towers between the roofs block
   the rest).
2. **No street line over about 200 m stays open at head height:** every long street has something across it. That
   includes the new ones: Kiln Street, Cut Road, Cooper Street, Ring Lane, Tallow Mews and the Embankment.
3. Roof-to-square lines are short and intended (about 100 m). Every overwatch roof has a stair door, and a zipline or
   a bridge lands on it, so it can be taken.

| Line | Length | What | Broken by (computed) |
|---|---|---|---|
| V1 | 852 m | Charter Boulevard end to end, at eye height | the Charter Stone, the viaduct's boulevard pier |
| V2 | 852 m | Charter Boulevard's south lanes | a bus slewed across West Row, the Queue, the Watch barricade's vans |
| V3 | 105 m | Lattice podium roof > the square | **open: the intended overwatch** |
| V4 | 107 m | Larkspur terrace > the square | **open: the intended overwatch** |
| V5 | 69 m | Exchange roof > the Market Hall roof | **open: Z4's landing is covered from Z2's** |
| V6 | 291 m | Fit-Out frame top > Assembly Gardens | Wick House |
| V7 | 300 m | the trackside walkway, station to station | Halden Station's roof, the signal cabin over the boulevard |
| V8 | 667 m | the Assembly axis, Cut Road to the Embankment | the Hall and its dome, the Charter Stone, the Exchange |
| V9 | 322 m | Watch House roof > the square | the west Gate screen |
| V10 | 636 m | West Row end to end | a mobile crane on West Row, a bus slewed across it |
| V11 | 636 m | Rail Street under the viaduct | the viaduct's piers |
| V12 | 425 m | Wren Court roof > the Embankment east | Wren Court's own wings, the Registry, Larch House |
| V13 | 164 m | Car park roof > the boulevard's west half | the median trees |
| V14 | 124 m | Larkspur terrace > the Arcade roof (SB4's ends) | **open: the bridge's two ends see each other** |
| V15 | 854 m | the Embankment end to end (the river front) | the Embankment's kiosks |
| V16 | 852 m | Kiln Street end to end | the Kiln Street barricade, a stalled lorry |
| V17 | 636 m | Cooper Street end to end | the Cooper Street checkpoint, a skip lorry |
| V18 | 852 m | Cut Road end to end | a jack-knifed lorry, a stalled lorry |
| V19 | 852 m | Tallow Mews and the Saltmarket | skips in the mews, the Saltmarket's stalls, Ringside |
| V20 | 636 m | Ring Lane end to end | lorries at the Coldline docks, a slewed van |
| V21 | 248 m | Fit-Out frame top > the Saltmarket | the Saltmarket's south rows |

- The blockers that are props are **builder data** (section 14): the Queue, the vans, the crane, the lorries, the
  skips, the kiosks and the stalls. If a playtest moves one, rerun the check.
- The **moving buses** are not counted: they cut lines only now and then.
- The **Gate screens** are part of the layout. They are two gantries of civic screens over the boulevard where it
  enters the square, clear below 4.5 m. They keep the boulevard's roofs from seeing into the square while leaving the
  street open below.
- At night a long lit street still reads far, so the blockers matter more, not less.

### 5.8 Travel times

These are seconds at a sprint (7 m/s) along the route graph in `layout.py`:
- walking costs 1.2 × its length (a grid's detours), plus 0.7 s per metre climbed and 0.2 s per metre down;
- lifts cost a 15 s average wait, the cradle 40 s, the Overline its average wait plus the ride, ziplines their speed;
- Medium halos take × 1.05, Heavy × 1.14;
- the times are outside a curfew.

| from \ to | Square | Exchange | Metro | Hall | Lattice | Watch Ho. | Market | Wren Ct | Fit-Out | Larkspur | Arcade | Halden Stn | Brand Pl. | Depot | Cooper Yds | Saltmkt | Bus gar. | Coldline |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Square** | – | 18 | 9 | 19 | 28 | 61 | 34 | 69 | 61 | 26 | 37 | 70 | 49 | 76 | 78 | 71 | 64 | 74 |
| **Exchange** | 18 | – | 18 | 36 | 46 | 68 | 41 | 51 | 79 | 44 | 24 | 87 | 63 | 90 | 85 | 88 | 82 | 75 |
| **Metro** | 15 | 24 | – | 34 | 43 | 64 | 34 | 75 | 77 | 41 | 37 | 85 | 64 | 91 | 81 | 86 | 79 | 88 |
| **Hall** | 19 | 36 | 27 | – | 38 | 79 | 52 | 87 | 72 | 44 | 55 | 64 | 67 | 75 | 96 | 52 | 45 | 92 |
| **Lattice** | 28 | 46 | 37 | 38 | – | 48 | 30 | 76 | 33 | 54 | 65 | 98 | 77 | 104 | 65 | 79 | 84 | 102 |
| **Watch Ho.** | 61 | 68 | 58 | 79 | 48 | – | 37 | 35 | 52 | 87 | 92 | 130 | 109 | 137 | 17 | 98 | 125 | 131 |
| **Market** | 34 | 41 | 28 | 52 | 30 | 36 | – | 54 | 63 | 60 | 55 | 104 | 82 | 110 | 53 | 105 | 98 | 103 |
| **Wren Ct** | 68 | 50 | 68 | 87 | 76 | 35 | 54 | – | 80 | 94 | 75 | 138 | 113 | 140 | 52 | 126 | 132 | 126 |
| **Fit-Out** | 61 | 79 | 70 | 72 | 33 | 52 | 63 | 80 | – | 84 | 98 | 103 | 110 | 105 | 69 | 48 | 75 | 135 |
| **Larkspur** | 26 | 44 | 35 | 44 | 54 | 87 | 60 | 94 | 84 | – | 23 | 44 | 34 | 61 | 103 | 74 | 67 | 59 |
| **Arcade** | 37 | 24 | 30 | 55 | 65 | 92 | 55 | 75 | 98 | 23 | – | 64 | 38 | 66 | 109 | 97 | 88 | 51 |
| **Halden Stn** | 64 | 81 | 73 | 58 | 92 | 124 | 98 | 132 | 97 | 38 | 58 | – | 45 | 21 | 141 | 84 | 43 | 70 |
| **Brand Pl.** | 49 | 63 | 57 | 67 | 77 | 109 | 82 | 113 | 110 | 34 | 38 | 51 | – | 51 | 126 | 108 | 75 | 28 |
| **Depot** | 76 | 90 | 85 | 75 | 104 | 137 | 110 | 141 | 105 | 61 | 66 | 27 | 51 | – | 153 | 92 | 52 | 54 |
| **Cooper Yds** | 78 | 85 | 75 | 96 | 65 | 17 | 54 | 52 | 69 | 103 | 109 | 147 | 126 | 153 | – | 112 | 141 | 148 |
| **Saltmkt** | 71 | 88 | 80 | 52 | 79 | 98 | 105 | 126 | 48 | 74 | 97 | 90 | 108 | 92 | 112 | – | 41 | 133 |
| **Bus gar.** | 64 | 82 | 73 | 45 | 84 | 125 | 98 | 132 | 75 | 67 | 88 | 49 | 75 | 52 | 141 | 41 | – | 99 |
| **Coldline** | 74 | 75 | 81 | 92 | 102 | 131 | 103 | 126 | 135 | 59 | 51 | 76 | 28 | 54 | 148 | 133 | 99 | – |

**The core is as tight as in v0.1.** The core rows are unchanged: the square is **under 40 s** from the Exchange, the
metro, the Hall, Lattice, the Larkspur, the Market and the Arcade. The new districts form a ring **64-78 s** out: the
bus garage 64, the Saltmarket 71, the Coldline 74, Cooper Yards 78. Each sits beside a quiet corner of the core:
- Cooper Yards is 17 s from the Watch House;
- the Saltmarket is 48 s from the Fit-Out and 52 s from the Hall;
- the Coldline is 28 s from Brand Plaza.

Corner to corner: S3 to S5 takes 197 s, S1 to S7 203 s.

**What a curfew changes** (computed with the curfew's routes; the core's trips are the same as in v0.1):

| Trip | Normal | In a curfew | Why |
|---|---|---|---|
| Lattice floor 4 > Larkspur terrace | 60 s | 77 s | the Skyway shuts: down to the street and up again |
| Larkspur terrace > Mercer Station | 48 s | 105 s | SB4 and SB5 shut |
| Lattice lobby > Row Shops | 35 s | 15 s | Lamp Alley's gate opens |
| Assembly Square > metro platform | 9 s | 36 s | the square's stairs shut; the Exchange's stay open |
| Wren Court courtyard > Quay Shops | 66 s | 20 s | Tanner Alley opens |
| Hall roof (east) > Treasury | shut | 15 s | the Treasury dock opens |
| Charter Boulevard (east) > Glasshouse Arcade | 14 s | 87 s | the Arcade's street doors shut (in by the metro only) |
| Assembly Hall > Treasury | shut | 1 s | the time lock opens |
| Kiln Street > the Saltmarket | 10 s through a shop | 10 s by Salt Alley | the south row's shutters drop as Salt Alley opens: the same trip, by a darker, narrower way |

## 6. Moving and interactable objectives

### 6.0 How they run

As on HOLLOW SUN (its section 6.0) and Harbour Yard's crane:
- a mover's pose is a pure function of the match tick (`maps::scripted_at`), so nothing is sent;
- a triggered mover sends one record when it starts;
- a switch sends one record when it changes.

| Kind | Pose is a function of | Sent | Here |
|---|---|---|---|
| **Cycle** | the match tick | nothing | the curfew (M1), the Overline (M2), the metro's timetable (M3), the cradle (M5), the Treasury's time lock (M6), **the buses (M8)** |
| **Triggered** | ticks since it was started | `{mover, script, start_tick}` | the lifts (M4), the Skyport taxi (M7) |
| **Switch state** | a host flag with the tick it changed | `{switch, state, tick}` | the vault door opened by the VAULT CARD; the Treasury's inner wicket |

Everything lives in one data file, `game/assets/data/new_maps/charter_cross.ron` (sketch at the end of this section).

### M1. The curfew (the signature system)

- **Cycle:** **420 s**. The first curfew is at **5:00**, then 12:00, 19:00 and 26:00 (four a raid).
- **The clock players read, at night:**
  - the city's light changes colour (section 12);
  - sirens;
  - CAIRN's PA: "Curfew begins in forty-five seconds. Please return to your homes.";
  - the Gate screens and every street screen show the time of the next curfew (a clock, not an ammo count).

| Time in the cycle (s) | Phase | What happens |
|---|---|---|
| −45 to 0 | **Warning** | Sirens at −45, −20 and −5 (map-wide). **The city turns amber**: screens, street lamps, the Gate screens. The Exchange's receivers take no new party (a beam already charging finishes). Lamp drones climb to their search height. The buses head for their next stop. |
| 0 to 75 | **Curfew** | **The city turns red.** **Shut:** the curfew shutters roll down in 3 s (101 shop units, the Lattice's and the Larkspur's boulevard doors, the Arcade's three street entrances); the Skyway's five fire doors close; the square's metro stairs E1 and E2 close (gates); the Overline holds at its stations with the doors shut; X1 is shut. **Open:** the gates of Market Lane, Lamp Alley, Tanner Alley and Salt Alley; **the Treasury's time lock** (the vault door and the dock's shutter). **Changed:** a ring of rising bollards (1.1 m, about 60) comes up round the square's edge and along the Queue, as new cover; lamp drones sweep the boulevard and the square with searchlights; the buses stand with their doors shut and hazard lights on. |
| 75 to 90 | **All clear** | Lights fade back to warm white over 10 s, as a teal "all clear" wave runs across the screens. Shutters and bollards go back down over 10 s. The bridges and E1/E2 open at 80, the Overline moves at 85, the buses move at 85, and X1 takes parties again at 90. **The Treasury door closes from 80 to 90** (it pushes, never hurts). |
| 90 to 375 | **Quiet** | |

- **Shut in:** nobody is trapped.
  - A shutter can be lifted from **inside** by hand (hold 4 s, loud), so nobody is stuck in a shop.
  - The Treasury's door has an **inner wicket** (hold 6 s, an alarm heard 80 m away) for whoever stays too long.
  - The Arcade's lower level always reaches the metro.
- **What it changes for play:**
  - The high, fast routes (the Skyway, the Overline) and the big shops close; the back alleys and the vault open; the
    square gets cover.
  - The fastest extract (X1) closes. The metro and the always-open exits do not.
  - A team that reads the clock loots the Treasury in the curfew and leaves by an alley before the all-clear.
- **How it runs:** a cycle on the tick.
  - The states of the doors, shutters, bollards and buses are pure functions of the cycle time.
  - The sirens, screens, light colours and searchlights are client effects of it.
  - The data lists every curfew door by id, so the builder can add or move them.

### M2. The Overline

- **What:** a light railway on a viaduct (z 12) along Rail Street. Two red two-car trains run on two tracks, shuttling
  between **Halden Station** and **Mercer Station** (316 m). Beyond the stations the track runs on over the north band
  and the Cut, and out of bounds over the river (scenery).
- **Cycle:** a 29 s ride and 22 s at a station; the trains pass each other over the boulevard. A train leaves each
  station every 51 s.
- **The car:** 2 × 18 m, glazed above a 1.1 m skirt (bullets pass the glass), sliding doors; up to 10 players. Its
  interior is lit at night.
  - Riders are carried (`CollisionWorld::carry`, as on the yard crane).
  - Players on the trackside walkway are pushed aside, never hurt.
- **In a curfew** it holds at the stations with the doors shut. Riders inside wait it out.

### M3. The metro train (X3)

- A red six-car train calls at Charter Square at **09:00, 17:00 and 25:00**. A chime sounds and the platform screen
  doors open. It waits **45 s**, then leaves east. Riders extract 30 s after it leaves (in the tunnel). Up to 10
  riders.
- None of the calls falls in a curfew.
- Between calls, empty trains pass behind the closed screen doors every 140 s (sound and a rush of light), so players
  learn the platform's rhythm.

### M4. The lifts

- The **Lattice scenic lift** (lobby to floor 4) and the **Larkspur's lift** (lobby to the terrace).
- Call buttons at each stop, 2 m/s, doors 4 s, 4 riders.
- Triggered movers (`{mover, script: "call_<stop>", start_tick}`).
- In a curfew the lifts still run; only the street doors shut.

### M5. The facade cradle

- A window-cleaning cradle on the Lattice's east facade over Hall Lane W, from the street to the podium roof (18 m).
- An open steel basket for 3, 0.6 m/s, 12 s at each end, an 84 s cycle. Riders are carried.
- It is slow and lit in view of the square: the way up when the stairs are held.

### M6. The Treasury's time lock

- It opens with the curfew (0 to 80 s) and closes from 80 to 90 s.
- The vault door is a round door 4 m across that rolls aside. The dock's shutter on Hall Lane E rises at the same
  time.
- **The VAULT CARD** (a map key item, CANON Q40) opens the vault door at any time, once: a switch, `{switch:
  "vault_card", state: open, tick}`, for 60 s.
  - The Bailiff carries one.
  - The Watch House's evidence locker holds one in 8 % of raids.
- **Two kerb turrets** at the Treasury dock wake at each curfew. They guard the dock, facing the lane.

### M7. The Skyport (X2)

- **Call:** the concierge desk in the Larkspur's lobby, from **3:00**; hold interact for 5 s. **Once a raid**: the
  first call is the only one.
- **The taxi:**
  - An autonomous four-seat air taxi lands on the terrace pad **75 s** after the call. If it is called in a curfew, it
    lands at the all-clear instead: CAIRN grounds air traffic.
  - It waits **20 s**, then takes off. Riders extract as it leaves.
- **Seen by all:**
  - the pad's ring lights up at the call, and the Gate screens announce it;
  - at night the taxi's lights are seen from the whole map as it comes in.

  Four seats for whoever is standing on the pad: the call is an invitation.

### M8. The empty buses (built now, DIRECTION_LOG 59)

- **What:** CAIRN's driverless city buses still run their routes. Three buses on three loops:

| Route | Loop (corners) | Length | Stops | A lap | Moving cover for |
|---|---|---|---|---|---|
| **Route 1, the west loop** | the boulevard's north lanes eastbound from Cooper Street (125, 319) to the square's west corner (404, 319); up Hall Lane W to Halden Street (404, 455); west along Halden to Cooper Street (125, 455); south down Cooper Street | 809 m | Lattice stop (320, 319), Cooper stop (125, 390) | 185 s | the boulevard's west half, Hall Lane W between Lattice and the Hall, Cooper Yards |
| **Route 2, the east loop** | the boulevard's south lanes westbound from Ring Lane (808, 291) to the square's east corner (556, 291); down Exchange Lane E to Mercer Street (556, 157); east along Mercer to Ring Lane (808, 157); north up Ring Lane | 751 m | Arcade stop (620, 291), Coldline stop (808, 225) | 176 s | the boulevard's east half under the Boulevard Bridge, Exchange Lane E between the Exchange and the Arcade, Mercer Street, the Coldline |
| **Route 3, the north loop** | Kiln Street eastbound from West Row (222, 568) to Rail Street (684, 568); north up Rail Street under the viaduct to Cut Road (684, 709); west along Cut Road to West Row (222, 709); south down West Row | 1,185 m | Saltmarket stop (349, 568), Garage stop (588, 568) | 248 s | Kiln Street along the Gardens, the Saltmarket's mouth, the bus garage, Cut Road |

- **On rails, in effect:** each bus follows a fixed closed spline through its corners (12 m corner radius) in the
  lanes the Queue leaves free:
  - the Queue holds the boulevard's south lanes west of the square and its north lanes east of it, so the buses take
    the other side;
  - their lanes miss every static blocker, the viaduct's piers and the turret posts;
  - the buses never enter the square.
- **Motion:**
  - 6 m/s cruise, 1.5 m/s² to start and stop, half speed through corners;
  - at each stop it waits 15 s with the doors open;
  - in a curfew it stops where it is at the warning's end, hazards on, and moves again at 85 s of the cycle.

  The whole timeline is a pure function of the match tick (`scripted_at`), as the Overline's is, so nothing is sent
  over the network. The three start at different phases.
- **Push, never hurt (the FRONTLINE trucks' rule, and the other movers'):**
  - A bus never waits for a player and never stops for an obstacle that is not in its data.
  - A player in its path is pushed sideways out of the swept box at up to 3 m/s, toward the nearer side. They are
    never damaged, never pushed through a wall (the push resolves against the collision world) and never run over.
  - A player standing on the roof or inside is a rider and is carried (`CollisionWorld::carry`).
  - Dropped items in its path are pushed along.
- **As cover:**
  - 12 × 2.6 m, 3.2 m tall.
  - The lower body to 1.2 m (battery floor, steel skirt) and the rear motor block stop bullets; the glass above
    passes them.
  - The doors open only at stops. At night the interior is lit, so whoever rides inside is seen.
  - Crouched behind a bus a player is covered, standing they are not.
  - The roof (3.2 m) can be mantled from a bus shelter or with a short jet.
- **Sound:** an electric whine, a door chime at stops and a soft horn at corners (heard 40 m), so players hear a
  bus coming round a block.
- **Bots:** bots treat a bus's swept box as a moving obstacle and do not path through it (a nav query against the
  bus's pose ahead).
- **FRONTLINE:** the same buses run on the same loops (FRONTLINE's moving cover). The curfew is off there, so they
  never pause.
- **Build:** step 4 of the build plan (section 14), with the other movers. Tests: the pose is a pure function of the
  tick; a lap time matches the data; a body on the path is pushed out of the swept box, never into a wall, with no
  damage; a rider on the roof is carried through every corner.

### Data sketch

```ron
// game/assets/data/new_maps/charter_cross.ron (proposal; movers, buses and the curfew). Times in seconds, design-frame metres.
(
    curfew: (
        period_s: 420.0, first_at_s: 300.0, warning_s: 45.0, length_s: 75.0, all_clear_s: 15.0,
        sirens_at: [-45.0, -20.0, -5.0],
        shut: ["shop_curfew_*", "lattice_blvd_doors", "larkspur_blvd_doors", "arcade_n", "arcade_s", "arcade_w",
               "sb1", "sb2", "sb3", "sb4", "sb5", "metro_e1", "metro_e2"],
        open: ["gate_market_lane", "gate_lamp_alley", "gate_tanner_alley", "gate_salt_alley",
               "treasury_door", "treasury_dock"],
        rise: (group: "square_bollards", height_m: 1.1, up_s: 2.0),
        treasury: (open: (0.0, 80.0), closing: (80.0, 90.0), wicket_hold_s: 6.0, alarm_m: 80.0),
        shutter_lift_hold_s: 4.0,
        extract_closed: [("X1", -45.0, 90.0)],
        overline_hold: (0.0, 85.0),
        buses_hold: (0.0, 85.0),
        light_tint: [(-45.0, "amber"), (0.0, "red"), (75.0, "all_clear"), (85.0, "normal")],
    ),
    movers: [
        (id: "overline", kind: Cycle, script: Shuttle(trains: 2, a: (689, 478, 12), b: (689, 162, 12),
            track_gap_m: 5.0, speed: 14.0, ease_s: 3.0, dwell_s: 22.0)),
        (id: "metro", kind: Cycle, script: Timetable(path: [(0, 280, -13), (480, 280, -13), (900, 280, -13)],
            calls_s: [540.0, 1020.0, 1500.0], dwell_s: 45.0, speed: 16.0, through_every_s: 140.0)),
        (id: "lift_lattice", kind: Triggered, script: Lift(at: (356, 400), stops: [0.0, 14.0], speed: 2.0, doors_s: 4.0)),
        (id: "lift_larkspur", kind: Triggered, script: Lift(at: (640, 352), stops: [0.0, 15.0], speed: 2.0, doors_s: 4.0)),
        (id: "cradle", kind: Cycle, script: Lift(at: (399, 362), stops: [0.0, 18.0], speed: 0.6, dwell_s: 12.0)),
        (id: "skyport", kind: Triggered, script: Flight(pad: (590, 352, 15), arrive_s: 75.0, wait_s: 20.0,
            seats: 4, once: true, earliest_s: 180.0)),
    ],
    buses: (
        speed: 6.0, accel: 1.5, stop_s: 15.0, corner_r: 12.0, push_mps: 3.0, size: (12.0, 2.6, 3.2), cover_z: 1.2,
        routes: [
            (id: "route1", corners: [(125, 319), (404, 319), (404, 455), (125, 455)], phase_s: 0.0,
                stops: [(320, 319), (125, 390)]),
            (id: "route2", corners: [(808, 291), (556, 291), (556, 157), (808, 157)], phase_s: 60.0,
                stops: [(620, 291), (808, 225)]),
            (id: "route3", corners: [(222, 568), (684, 568), (684, 709), (222, 709)], phase_s: 120.0,
                stops: [(349, 568), (588, 568)]),
        ],
    ),
    switches: [ (id: "vault_card", at: (480, 414, -6), hold_s: 2.0, open_s: 60.0) ],
)
```

## 7. Extracts

Extracts are beam stations (`design/LORE.md`, DIRECTION_LOG 43), and the city is full of them: the Exchange is the
biggest station on Hesper, and the metro and the air taxi carry a frame out to a receiver beyond the map. Each player
sees **four**: the three shared ones and their side's own.

| Extract | Kind | Where | Condition | Stand | For | What makes it contested |
|---|---|---|---|---|---|---|
| **X1 The Exchange** | conditional | the beam hall (480, 202) | Open except from the curfew's warning to its all-clear (−45 to 90 s of the cycle). **One party a beam**, 40 s to recharge. | 10 s in a receiver gate | everyone | The hot zone's own exit, 18 s from the square. Its beam is a pillar of light through the glass vault, seen across the night sky from the whole map. It closes exactly when the Treasury opens. |
| **X2 Skyport** | called, once | the Larkspur terrace pad (590, 352), z 15 | Called at the concierge desk (from 3:00); lands 75 s later, waits 20 s. **4 seats, once a raid.** | Aboard when it leaves | everyone | The whole map sees the call. Nothing higher overlooks the pad (the tower above it is sealed), but SB2, SB3, SB4 and the lift all arrive on the terrace. |
| **X3 Charter Square metro** | timed ride | the platform (480, 269), z -13 | The train calls at 09:00, 17:00 and 25:00 and waits 45 s. 10 riders. | Aboard when it leaves; out 30 s later | everyone | Underground, close quarters, five ways in; a chime warns the concourse. |
| **X4 The Outfall** | always | the storm drain under the Embankment's west end (30, 31), z -2 | Always open. | 8 s inside the grate | **east spawns** | In the far south-west: east players cross the whole map, past Wren Court, Chandlers Row and the Boatyard. |
| **X5 Cut Ramp** | always | the expressway's on-ramp (730, 713), down into the Cut | Always open. | 8 s on the ramp below the barrier | **west spawns** | In the far north-east, past the bus garage and Ringside. |

- **Each side's always-open extract is in the opposite corner,** so every player crosses the map at least once.
- **Data:** `rules.ron` gains three extract kinds: `CycleGated(cycle: "curfew", closed: (start, end))`,
  `Called(mover, once)` and `Ride(mover, leave_s)`. HOLLOW SUN proposes `Ride` too, so it is one kind for both maps.

| Spawn | Side | to the Square | nearest POI | Extracts (s to the extract point) |
|---|---|---|---|---|
| S1 Kiln Street West | W | 105 s | Kiln Terraces 11 s | X1 123; X2 141; X3 114; X5 136 |
| S2 Boulevard West | W | 80 s | Cooper Yards 15 s | X1 97; X2 121; X3 88; X5 184 |
| S3 Embankment West | W | 98 s | Wend Boatyard 21 s | X1 80; X2 132; X3 98; X5 199 |
| S4 West Row North | W | 95 s | Salt Hall 13 s | X1 113; X2 121; X3 104; X5 87 |
| S5 Kiln Street East | E | 111 s | Coldline lorry yard 24 s | X1 125; X2 91; X3 120; X4 219 |
| S6 Ring Road | E | 68 s | Coldline hub 14 s | X1 82; X2 69; X3 77; X4 169 |
| S7 Embankment East | E | 99 s | Coldline Quay 13 s | X1 87; X2 83; X3 93; X4 142 |
| S8 Water-taxi pier | E | 79 s | Quay Shops 48 s | X1 62; X2 111; X3 79; X4 108 |

- The shared extracts are 1-2 minutes from any spawn.
- The always-open ones are 1.5-3.7 minutes, longer than in v0.1 because the map is bigger.
- The worst pair is S5 to X4 (219 s); section 15 asks whether to accept it.
- On average the sides are even: 98 s to the square from the west, 89 s from the east.

## 8. Spawns, AI and the boss

### 8.1 Players: drop pods

- Frames arrive by **drop pod** into the streets at the raid's start (pods land over 6 s). There are no spawns later
  in the raid.
- Eight zones on the edges, four a side, two points each; a squad drops together.
- **No-drop zones:** every roof, every building, the Overline, and within 15 m of a tower (pods need open sky between
  the towers). At night each pod's falling light is seen across the city.

| Zone | Side | Where | Layer |
|---|---|---|---|
| S1 Kiln Street West | W | (16, 563) | street |
| S2 Boulevard West | W | (16, 306) | street |
| S3 Embankment West | W | (175, 31) | the Embankment, z -2 |
| S4 West Row North | W | (222, 713) | street |
| S5 Kiln Street East | E | (868, 563) | street |
| S6 Ring Road | E | (868, 306) | street |
| S7 Embankment East | E | (860, 31) | the Embankment, z -2 |
| S8 Water-taxi pier | E | (655, 10) | the pier, z -2 |

The side is the map's half: west or east of the Assembly axis. Ten players fill five zones, and the host picks zones
far apart.

### 8.2 AI operators

These are bot players (`ENEMIES.md` part A, the Claimants). The proposal is the same as on the other new maps (CANON
Q47):
- up to **4** fill a raid below the cap, some dropping in late;
- each picks two loot places on its side from the route graph in `layout.py`, then its side's extract;
- none goes into the Treasury;
- they ride the Overline, the lifts and the buses only once bots can use movers (`ENEMIES.md` C11);
- the curfew's doors are in the navigation data as edges with a cycle state, so a bot does not walk into a shutter.

### 8.3 The machines: the Civic Watch

These are variants (skins and small changes) of `ENEMIES.md`'s roster (CANON section 5), in the Watch's navy and
white with a chequered band. Their blue-and-amber sensor lights read well at night.

| Group | Variant (roster unit) | Count | Chance | Where | Behaviour |
|---|---|---|---|---|---|
| Watch front | **kerb turrets** (PICKET) | 2 | 100 % | the Watch House's front on West Row | On from the start; an EMP or their rear power box stops them. |
| Treasury dock | kerb turrets (PICKET) | 2 | 100 % | Hall Lane E at the dock | **Wake only in a curfew**, facing the lane: the price of the dock route. |
| Market beat | **beat dogs** (HOUND) | 3 | 100 % | Mercer St > Wren Court > the Embankment west | Patrol; in a curfew they move to the alley gates. |
| North beat | beat dogs (HOUND) | 2 | 70 % | the Fit-Out > Halden St > the Gardens | Patrol. |
| Saltmarket beat | beat dogs (HOUND) | 2 | 100 % | the Saltmarket > Assembly Walk > Kiln Street | Patrol; in a curfew they guard Salt Alley's gate. |
| Cooper beat | beat dogs (HOUND) | 2 | 70 % | Cooper Lane end to end | Patrol. |
| Arcade pair | beat dogs (HOUND) | 2 | 50 % | inside the Glasshouse Arcade | Lie in the shops; chase when a frame comes within 15 m. |
| Lamp drones | **lamp drones** (LOOKOUT) | 2 | 100 % | a loop over the boulevard and the square, z 30 | Mark frames for the dogs; in a curfew they sweep with searchlights. Drawn to zipline, lift and bus-roof noise. |
| Tunnels | **gutterbugs** (SKITTER, street-sweeper shells) | 2 swarms of 5 | 60 % | the Watch tunnel, the metro's track ends | Swarm out of drains when a frame passes; never on the platform. |

That makes up to **27 machines** plus the boss group, within `ENEMIES.md`'s cap (32 alive, 20 active). The roofs have
none: they are the players'. No respawns.

### 8.4 The boss: THE BAILIFF (35 % of raids, decided)

A new caretaker prime (CANON section 4.1 proposes one raid boss per map; this is this map's own, built from its
systems):

| | Proposal |
|---|---|
| **What it is** | CAIRN's curfew enforcer: an upright machine 3.4 m tall in the Watch's navy and white, a chequered band at the waist; a domed loudhailer head with one wide amber lamp (a beam at night); one arm a folding riot barrier it carries as a shield (front-only armour); the other a launcher of **stun nets**. It speaks only in CAIRN's polite curfew notices. Original design. |
| **Spawn chance** | **35 % of raids** (CANON Q20's third). Campaign missions: 100 %. |
| **Spawn points** | B1 Watch House 50 %, B2 Assembly Square 30 %, B3 the Treasury door 20 %. |
| **Guards** | 2 beat dogs ("constables") within 15 m; it calls the nearest lamp drone when hurt. |
| **Leash** | The hatched ground on the plan: the core's west half from Mercer St to the boulevard (x 130-562), the square, the Exchange, the Hall and the Treasury. |
| **Patrol, on the curfew clock** | **Quiet:** it walks the Watch House > Mercer Market > the Exchange > the square, and back. **Warning:** it goes to the square and stands by the Charter Stone. **Curfew:** it **guards the Treasury** (the vault stair, then the dock), the moment the vault is open. **All clear:** back to the Watch House. Players who learn the clock know where it is. |
| **Attacks** | Stun net (roots a frame for 1.5 s, no damage, 8 s cooldown, dodged by sliding); a riot-barrier shove; a sidearm burst; "**bollard call**": raises a line of bollards across a lane to cut a retreat (from the curfew's bollard set; only in the square and Hall Lane). |
| **Weak points** | The lamp (head), the shield arm's hinge, the power pack on its back (flanking pays). |
| **Loot** | The **VAULT CARD**, guns worth an evidence locker (the `evidence` profile), and its own halo cores (Epic to Legendary). |

## 9. Loot

### 9.1 Where the loot is

- **Containers:** CONTAINERS.md's general set; two of OPALINE's (any map may use any container: `luggage_trolley` for
  the Queue's luggage, `cash_cart` for the Treasury); and this map's three (9.2).
- **Loose spots** use the `shelf`, `desk` and `ground` box types (`LOOT_SPAWNS.md`).
- Counts are **spots**. Groups and `spawn_chance` pick about 70 % of them each match.

| Place | Tier | Containers (spots) | Loose spots |
|---|---|---|---|
| The Treasury | L4 | 4 deposit_wall, 2 cash_cart, 1 secure_safe, 2 frame_canister | 4 shelf (core racks) |
| The Exchange | L3 | 6 luggage_trolley, 2 parcel_locker, 1 deposit_wall (the left-luggage office), 1 weapon_case, 1 med_case | 6 ground (the Queue's luggage), 2 desk |
| Charter Square station | L3 | 3 parcel_locker, 2 locker (staff room), 1 med_case, 1 ewaste_cage | 4 ground |
| Assembly Hall | L3 | 3 filing_cabinet, 1 secure_safe (the speaker's office), 1 weapon_case (the Watch desk) | 6 desk |
| Watch House | L3-L4 | 4 evidence_locker, 1 secure_safe (the armoury), 2 weapon_case, 2 ammo_box, 4 locker, 1 med_case | 4 desk |
| Lattice Tower | L3 | 6 filing_cabinet, 2 locker, 1 secure_safe (the boardroom), 1 ewaste_cage (the server room), 2 backpack | 10 desk, 2 shelf |
| Larkspur Hotel | L3 | 3 luggage_trolley, 1 secure_safe (the concierge's), 2 cooler (the bar), 2 duffel, 1 med_case | 4 desk, 4 shelf |
| Glasshouse Arcade | L2-L3 | 4 parcel_locker, 3 supply_crate (stock rooms), 2 cooler (food court), 2 gang_box, 1 weapon_case | 10 shelf (open shops) |
| Mercer Market and the Market Hall | L2 | 4 supply_crate, 3 cooler, 2 gang_box, 2 parcel_locker, 2 duffel | 12 shelf, 4 desk |
| Row Shops, Quay Shops | L1-L2 | 3 supply_crate, 2 gang_box, 1 parcel_locker | 8 shelf |
| Wren Court | L2 | 6 locker (flats), 3 backpack, 2 duffel, 2 med_case, 2 parcel_locker (the lobby) | 8 desk, 4 shelf |
| West Row Car Park | L1 | 2 gang_box, 2 backpack (in cars) | 6 ground |
| The Fit-Out | L2 | 3 gang_box, 2 supply_crate, 1 ewaste_cage | 4 ground |
| Overline Depot and stations | L2 | 2 gang_box, 2 ewaste_cage, 2 parcel_locker (stations), 1 locker | 2 ground |
| *new:* Cooper Yards | L1-L2 | 4 parcel_locker (stair halls), 3 med_case (the pharmacy), 2 cooler, 3 backpack | 10 shelf |
| *new:* the Saltmarket and Salt Hall | L2 | 4 cooler, 3 supply_crate, 2 gang_box, 2 duffel, 1 weapon_case (a stall's back room) | 12 shelf, 4 ground |
| *new:* Wend Boatyard, Chandlers Row | L1-L2 | 2 gang_box, 2 supply_crate, 1 ammo_box (the ferry office) | 6 shelf |
| *new:* Kiln Works, Kiln Terraces, the Mews | L1-L2 | 3 gang_box, 1 ewaste_cage, 2 parcel_locker | 6 ground |
| *new:* the bus garage, Kiln Court | L2 | 2 gang_box, 1 ewaste_cage, 2 locker (dispatch), 1 secure_safe (the dispatch office), 1 parcel_locker | 4 ground, 2 desk |
| *new:* the Coldline | L2 | 6 parcel_locker (the hub's wall), 3 cooler (cold store), 2 supply_crate, 1 ewaste_cage | 6 ground |
| The Queue, the buses and the streets | L1 | 4 luggage_trolley, 2 backpack (2 more ride the buses) | 8 ground |
| The Embankment | L1 | 1 supply_crate, 1 cooler | 4 ground |
| **Total** | | **about 225 spots (about 155 present a match)** | **about 185 spots (about 130 present)** |

- That is about 15 containers a player at ten players. Most of the new spots are L1-L2, so the rich loot stays where it
  was: the Treasury, the armoury and the safes, in the hot zone and the Watch House.
- The new districts give a quieter first ten minutes to the players who drop at the edges.
- The Queue's luggage gives a reason to cross the open boulevard.

### 9.2 Three containers of this map

New entries for `CONTAINERS.md`, built procedurally in the ink-and-cel kit with every moving part on its own
(DIRECTION_LOG 53):

| Container | Look | Size (m) | Parts (compartments) | Grid | Bag | Where |
|---|---|---|---|---|---|---|
| **DEPOSIT WALL** (`deposit_wall`) | A brushed-steel wall unit of twelve small doors in a 3 × 4 grid, each with a brass number plate (no text: dots) and a keyhole; a keypad pillar beside it with a lit keypad. | 1.6 × 0.5 × 2.0 | 12 doors, 12 compartments; `part_empty_chance` 0.6 | 2 × 2 each | `secure` 1, `good` 2, *`frame`* 1 | the Treasury 4, the Exchange's left-luggage office 1 |
| **PARCEL LOCKER** (`parcel_locker`) | A street parcel-locker bank in civic navy and white: eight doors of three sizes, a small lit screen, a canopy. | 1.8 × 0.6 × 1.9 | 8 doors, 8 compartments; `part_empty_chance` 0.5 | 2 × 2 (small) to 4 × 3 (large) | `plain` 3, `meds` 1, *`parts`* 1 | stations, the Arcade, the Market, Wren Court's lobby, the Exchange, Cooper Yards, the Coldline |
| **EVIDENCE LOCKER** (`evidence_locker`) | A tall locker with mesh-fronted doors and a tag clipboard, a hazard-yellow seal strip across it. | 1.2 × 0.7 × 2.0 | left door (seized weapons), right door (seized goods) | 4 × 5 | `weapon` 2, `good` 1, *`explosive`* 1 | the Watch House 4 |

```ron
// Additions to game/assets/data/loot_boxes.ron (proposal; the odds are placeholders).
tickets: {
    "evidence": (types: {Weapon: 3, Attachment: 2, Throwable: 1}, raise: (epic: 0.08, rare: 0.15)),
    "reserve": (types: {Core: 4, Attachment: 1}, raise: (legendary: 0.06, epic: 0.20, rare: 0.25)),
},
boxes: {
    "deposit_wall": (name: "DEPOSIT WALL", prop: "deposit_wall", grid: (2, 2), pulls: (0, 1),
        bag: [("secure", 1), ("good", 2), ("frame", 1), ("reserve", 1)]),
    "parcel_locker": (name: "PARCEL LOCKER", prop: "parcel_locker", grid: (4, 3), pulls: (0, 2),
        bag: [("plain", 3), ("meds", 1), ("parts", 1)]),
    "evidence_locker": (name: "EVIDENCE LOCKER", prop: "evidence_locker", grid: (4, 5), pulls: (1, 3),
        bag: [("evidence", 2), ("good", 1), ("explosive", 1)]),
},
cabinets: { parts: {
    "deposit_wall": [/* door 1 .. door 12, one compartment each */],
    "parcel_locker": [/* door 1 .. door 8, one compartment each */],
    "evidence_locker": [("left door", 0), ("right door", 1)],
} },
```

- **The Treasury's core racks** are loose `shelf` spots rolled from `reserve` (halo cores and core blanks): the reason to
  go in.
- **Keys:** the **VAULT CARD** (a map key, 1 × 1). The Bailiff drops it, and the Watch House's evidence locker holds it
  in 8 % of raids.
- **Battle royale:** each box takes its `br_` twin, as today. The BR has no magazines (DIRECTION_LOG 45).

## 10. PvE campaign hooks

`CAMPAIGN.md` has no chapter on this map yet. Three missions that use its systems are proposed as a side chapter on
Hesper, or folded into the chapter that reveals the Hush:

| # | Mission | Goal | Set pieces | Enemies | Boss |
|---|---|---|---|---|---|
| A | **THE QUEUE** | Follow the Queue from the boulevard to the Exchange, clear the hall, and pull the **night log** from the departures office: 31,402 departures to one code. Carry the log core down to the metro and ride the 09:00 train out. | The Queue, the Exchange, the metro's timed train (RIDE). | Beat dogs, gutterbugs in the tunnel. | None |
| B | **CURFEW** | Get into the Treasury during a curfew, find which deposit boxes CAIRN has been emptying (the courier manifests), and hold the vault until the next curfew opens it again, then leave by the dock and an alley. | The curfew as a hazard cycle, the time lock, the inner wicket, the bollards. | Kerb turrets at the dock, lamp drones' searchlights. | THE BAILIFF guards the door. |
| C | **LAST FARE** | Call the Skyport, hold the Larkspur terrace until the taxi comes, and fly a recovered courier drone out. The Skyway bridges are the approaches to hold. | The Skyport (called), the Skyway's fire doors, the lifts. | Beat dogs up the stairs, lamp drones. | None |
| D | **NIGHT ROUTE** (new) | Ride Route 3 from the bus garage round the north loop to recover the dispatch logs from the garage and the Signal House's terminal, while the Saltmarket's beat hunts the bus. | The buses (riding, moving cover), the Saltmarket. | Beat dogs, a lamp drone. | None |

## 11. How it plays

### 11.1 PvP extraction (decided first: 30 minutes, ten players)

1. **0:00-3:00, the drop.**
   - West players land by Kiln Street, Cooper Yards, the Boatyard and West Row North; east players by Kiln Street
     East, the Ring Road, the Coldline Quay and the pier.
   - The first loot is the districts: tenements, the Saltmarket, the Coldline, the boatyard sheds, the car park, the
     Fit-Out.
   - The buses pass through every district in the first minutes.
2. **3:00-5:00, the first wave reaches the square** (68-111 s from the spawns). The Skyport can be called from 3:00.
   **The first curfew at 5:00** catches the first wave: the city turns red, the shops shut, the Treasury opens, and
   the Bailiff walks to its door.
3. **5:00-12:00, the deep buildings.** Teams work through Lattice, the Larkspur, the Arcade and the Watch House's
   armoury. **The 09:00 metro** pulls the hot zone underground.
4. **12:00-27:00, the curfews.**
   - Each curfew (12:00, 19:00, 26:00) is a Treasury window and a lockdown of the high routes.
   - The hot zone's ways out are the 17:00 and 25:00 trains and the Exchange between curfews.
   - The always-open corners are the long walk, through the districts.
5. **27:00-30:00, the last chances:** the Exchange after the last all-clear, and the corners.

**Roles the map supports:**
- **Close fighters** in the shops, both markets, the metro, the Watch tunnel, the Treasury, Wren Court's galleries
  and Cooper Lane.
- **Mid-range fighters** on the streets (the Queue, the barriers, the median, the buses), the Arcade's galleries and
  the Skyway.
- **Overwatch** on the podium roofs over the square (about 100 m). These are always reachable by a stair, a bridge
  and a zipline, so a held roof can be taken.

**Counterplay built in:**
- the curfew shuts the roofs' bridges, so overwatch has to come down or be cut off;
- the alleys open when the streets are lit red and swept by searchlights;
- the buses give a crossing team rolling cover;
- the Skyport is open to anyone who reaches the pad.

### 11.2 Other modes

| Mode | Fit | How |
|---|---|---|
| **FRONTLINE** (tug of war, DIRECTION_LOG 50; decided second) | **Very good.** Charter Boulevard is a natural chain. | Five posts along the boulevard: **P1 the Watch yard** (200, 230), **P2 the Market Hall** (356, 226), **P3 Assembly Square** (480, 306), **P4 the Glasshouse Arcade** (620, 225), **P5 Brand Plaza** (752, 267). The active area is the band y 150-462 from Cooper Street to Ring Lane, with spawns on Cooper Street and Ring Lane. The buses (M8) run Routes 1 and 2 as the moving cover FRONTLINE expects (they push, never hurt); Route 3 runs outside the band. The curfew is off; the shutters stay in their curfew state for each post (data). 5v5. Needs a chain in `frontline.ron` and `frontline` on the card. |
| **TDM / FFA** | Good, as a cut-out. | The Mercer Market, the Exchange and the square's west half (x 228-550, y 150-376: about 320 × 230 m); spawns per DIRECTION_LOG 54 (FFA's own set, out of sight). |
| **Battle royale** (decided: a small test, later) | A small test. | At 0.68 km² it is half of Landfall Valley, which seats 24 on 1.43 km². A solo BR of up to 12-16, pods into the streets, the circle's last phases on the square, the Saltmarket or Mercer Market. Loose rounds, no magazines (DIRECTION_LOG 45). |

## 12. Art direction: ink and cel, at night

Harbour Yard's style (DIRECTION_LOG 46-48): flat bright colour per surface, a cel shader with banded light, black ink
outlines, a saturated but calm environment, players that stand out. **The user chose night (DIRECTION_LOG 59)**: the
city's lights, signs and windows carry it.

DIRECTION_LOG 46 disliked "too dark and somber", so this is a **bright night**:
- a deep blue sky, never black;
- a large moon as a cool key light;
- every street lit;
- the ink outlines and flat colour keep shapes readable.

The concept below shows the target.

![the square at night](../../../art/mocks/maps/capital_city/concepts/02_square_skyline_night.png)

### Light

- **Key: Lisle, the moon.** A cool blue-violet directional light, about 35° high from the south-east, with the
  shadows. It gives every surface a readable cool side. There are three cel bands, as by day, but the bands are blue,
  violet and deep violet.
- **Sky:** a gradient from deep blue `#1E2A55` overhead to `#3A4C8A` at the horizon, with a warm city glow
  `#6A5A8A` low over the towers. Stars are sparse. The ambient (sky) term is kept high, so no surface falls below
  about 25 % of a lit street's brightness.
- **The city's lights do the rest, mostly as emissive surfaces, not lights:**
  - *Street lamps:* warm white `#FFE2A8` heads. The pools of light on the ground are **decals** (a flat radial
    gradient in the cel style), not real lights. Every street and lane is lit at least every 25 m.
  - *Tower windows:* the window-band shader lights a scattered share of windows, warm `#FFD38A` and cool `#A9E4F0`,
    seeded per tower, so the skyline reads as lit bands. The sealed towers stay lit: that is CAIRN's decoy.
  - *Signs and screens:* shop signs (shapes and colours, no text), the street screens, the Gate screens.
  - *Crowns and beacons:* Brand's lit crown, Coal's glow (orange glass lit from within), Ringside's red beacon, the
    cranes' red aircraft lights.
  - *Moving lights:* the Overline's lit cars, the buses' lit interiors and headlights, the Queue's headlights, the lamp
    drones.
  - *Interiors:* lit by emissive ceiling panels plus a few unshadowed point lights per cell (section 13). Open shops
    glow onto the pavement; shuttered ones are dark ribbed faces with one small red light.
- **The alleys are the dark places:** Market Lane, Lamp Alley, Tanner Alley, Salt Alley and the Watch tunnel. They
  have only a doorway lamp every 30 m and the ambient. They are dark enough to feel unsafe, never so dark a frame
  vanishes:
  - frames keep their rim light (`ally_rim.wgsl`);
  - the players' teal and coral accents are emissive and are kept off every large surface of the map.
- **Readability rules:**
  - no large black areas;
  - silhouettes against lit backgrounds wherever a lane ends on a lit street;
  - a fixed exposure (no eye adaptation);
  - bloom only on emissive surfaces, kept low.

### The curfew, in light (it must read from anywhere)

| Phase | Lights | Shutters and doors | Sound |
|---|---|---|---|
| Quiet | warm white lamps, mixed window light, screens in calm teal and white | open fronts glow | the city's hum, the buses' whine |
| **Warning** (−45 s) | **all civic screens, street lamps and the Gate screens turn amber `#FFB020`** and pulse; the Exchange's beam pillar dims | — | sirens at −45, −20, −5; CAIRN's PA |
| **Curfew** (0-75 s) | **lamps and screens turn red `#E23D2E`**; tower windows switch off in a wave from the top down (a shader uniform), leaving only the crowns; open shop signs go dark as their shutters drop; each dropped shutter shows a red strip light; the lamp drones' **white searchlights** sweep the boulevard and the square; the alley gates' amber lamps blink as they open; the Treasury's door frame glows | shutters roll down in 3 s; the Skyway's fire doors close; the bollards rise | a low drone under everything |
| **All clear** (75-90 s) | a teal wave runs across every screen; the lamps fade back to warm white over 10 s; the windows come back on from the bottom up | shutters and bollards go back over 10 s | a three-note chime |

Seen from anywhere, a red city means a curfew. Players who cannot see a screen still see the skyline change.

### Palette (sRGB, flat per surface; the lit colours, before the night's banding)

| Surface | Colour | Note |
|---|---|---|
| Street asphalt | slate `#5E6678` | lane marks white; kerbs pale; the lamp decals warm it |
| Pavements, the square's paving | `#B9B2A6`, joints `#A79C86` | lit by lamps to warm cream |
| Civic stone (the Exchange, the Hall, the Registry) | warm white `#EEE8DC`, sand `#D8C7A6` | uplit: the brightest big surfaces, so the hot zone pops |
| The Hall's dome | gold `#E9C766`, lit from below | the axis's landmark |
| Tower glass, in bands | dark teal `#3E5A6E`, mullions `#C9CED6`, lit windows `#FFD38A` / `#A9E4F0` | window grids are a shader pattern, not geometry |
| Brand Tower | white `#F2F1EC`, lit crown | |
| Coal Tower | orange glass `#E08A3C`, glowing | |
| Shophouse and tenement fronts | cream `#EFE2C6`, terracotta `#C9785A`, sage `#9BB07A` | |
| Awnings, the Saltmarket's stalls | mustard `#E8B83A`, plum `#8A5A9E`, sage `#7C9A5E`; strings of warm lamps | small surfaces; players' teal and coral stay off big ones |
| Roller shutters | ribbed grey `#6C707A` with a small red light | a shut unit reads at a glance, even at night |
| Civic Watch | navy `#2E4F8F`, white, a chequer band; curfew amber `#FFB020` | |
| Moving things (the Overline, the metro, the cradle, the Skyport's ring) | signal red `#E23D2E`, lit | as on HOLLOW SUN: moving things are red |
| The buses | pale yellow-green `#C8D63A` body, lit interior | a different colour from the red rail, so they read as street movers |
| Metro tiles | cream `#F1E6CC`, ochre stripe `#E3A63B` | lit evenly; the metro looks the same by day or night |
| Trees and gardens | sage `#5E7A4E`, olive `#7F8350` | uplit in the Gardens |
| Shadows | violet `#3A3566` | coloured shadows (DIRECTION_LOG 46) |
| Sky | `#1E2A55` to `#3A4C8A`, city glow `#6A5A8A` | |

### Landmarks and skyline

From any street the skyline reads at night:
- **Brand** (white, the tallest, a lit crown) in the south-east;
- **Coal** (orange, glowing) in the east;
- **Lattice** (a lattice of light) in the west;
- **Ringside** (a red beacon) in the north-east, **Tallow House** in the north-west;
- the **Larkspur** (slim, with a lit crown) north-east of the square;
- the **dome** on the axis, and the lit **Overline** across the east.

Thirteen far shells outside the bounds continue the lit skyline on every side (`SKYLINE_RING`).

### Concept pictures

- **The target (night):** `02_square_skyline_night.png` above. It was rendered for v0.2 with the same seed and prompt
  style as 02.
- **The other six** are the v0.1 set, at golden hour. They still hold for forms, props and colours of surfaces, but
  not for light.
- The plan, not the pictures, is the layout.

| | |
|---|---|
| ![street](../../../art/mocks/maps/capital_city/concepts/01_street_boulevard.png) | ![square](../../../art/mocks/maps/capital_city/concepts/02_square_skyline.png) |
| **1. Charter Boulevard and the Queue.** The shophouses with open and shuttered fronts, the Queue behind crowd barriers, the Overline crossing ahead, the Gate screens. | **2. Assembly Square** (by day). The Charter Stone and fountains, the dome, the Exchange's glass vault, Brand, Coal and Lattice. |
| ![metro](../../../art/mocks/maps/capital_city/concepts/03_metro_station.png) | ![lobby](../../../art/mocks/maps/capital_city/concepts/04_lattice_lobby.png) |
| **3. Charter Square station.** Cream and ochre tiles, screen doors, the red train, left luggage. | **4. The Lattice lobby.** The atrium, the scenic lift, the sage-striped desk, the turnstiles, the viaduct outside. |
| ![terrace](../../../art/mocks/maps/capital_city/concepts/05_skyway_terrace.png) | ![above](../../../art/mocks/maps/capital_city/concepts/06_birds_eye.png) |
| **5. The Larkspur terrace and the Boulevard Bridge.** The pool, the Skyport pad and its air taxi, SB4 over the boulevard. The model drew the zipline as a cable car: read it as a plain cable. | **6. From above.** Mood only, v0.1's size: it adds a river bridge the plan does not have. |

### Props from `harbour/props.rs` to reuse

| Group | Props |
|---|---|
| Street furniture | `street_lamp`, `traffic_light`, `bus_shelter`, `bench`, `litter_bin`, `vending`, `hydrant`, `planter`, `ev_charger`, `jersey_barrier`, `water_barrier`, `cones`, `boom_barrier`, `gate_booth`, `life_ring` (the Embankment) |
| Vehicles | `service_van` (the Watch's vans in navy), `scissor_lift`, `light_tower`, `pallet_jack` |
| Building and site | `hvac`, `substation`, `genset`, `site_cabin`, `skip`, `wheelie_bins`, `pallets`, `crates`, `drums`, `cable_reel`, `gas_cage`, `pipes`, `toilet` |
| Nature | `bush_round`, `grass`, `agave` (planters) |

### New props and kit

| Kind | Props |
|---|---|
| Building kit | tower shells (box, setbacks, a crown; the window-band shader with lit windows and the curfew wave), podium walls with storefront bays (open, shuttered, curfew shutter), shophouse and tenement modules (two storeys of shops, boarded flats above, awning, balcony, washing lines), the Exchange's glass vault and receiver gates, the Hall's dome and colonnade, deck-access galleries (Wren Court), car park decks and ramps, the Fit-Out's bare frame and scaffold stairs, the tower crane, parapets |
| Transit | the Overline viaduct (deck, piers, rails), two stations, the train car, the signal cabin; metro platform, screen doors, the metro train, tunnel mouths, escalators, ticket barriers; **the city bus** (moving, with lit interior and doors), bus stops with lit shelters, the bus garage's bays and wash gantry |
| Civic | the Charter Stone, fountains, the Gate screen gantries, street screens, crowd barriers (navy-and-white), rising bollards, parcel lockers, kiosks, lamp decals |
| Districts | market stalls with strings of lamps (the Saltmarket), Salt Hall's cold counters, boat hulls on cradles, a travel hoist, kilns and a gantry crane, garage doors, conveyors and loading docks, reefer lorries |
| Vehicles | the driverless city car (two sizes), the stalled bus (the Queue), a stalled autonomous lorry, the air taxi, water taxis and a barge (all flat and procedural, DIRECTION_LOG 47) |
| Interiors | office desks, partitions, a reception desk, lobby sofas, hotel bar and ballroom tables, pool loungers and parasols, shop counters and shelving, market stalls, the flats' furniture (or Landfall Valley's sets, flattened), cell bars, the armoury's racks, vault shelving and core racks, luggage piles |
| Machines | the Civic Watch's liveries for HOUND, PICKET, LOOKOUT, SKITTER; THE BAILIFF |
| Containers | deposit wall, parcel locker, evidence locker |

## 13. Performance

A dense city at night is the most expensive kind of map to draw: many walls, many windows, many props, many lights,
long views down the streets. Landfall Valley and Old Haven already lag (DIRECTION_LOG 46) and were fixed with the
merge (`map_perf.ron`). This map is planned for that from the start, and the bigger size makes it matter more.

- **Occlusion by blocks (the big win).**
  - The city is cut into **cells**: each street segment between two crossings, each block's courts, each building's
    floors, the metro, the Treasury.
  - A **potentially visible set** (PVS) for each cell is computed **offline** by a script from the boxes in
    `layout.py`. It casts rays from sample points in each cell, at eye height and at roof height, against the
    buildings and towers, and stores the result in data.
  - At runtime the camera's cell switches the others on or off: a player in the Saltmarket never draws the Coldline
    or the Arcade's interior.
  - The towers are perfect occluders for this. Glass is not an occluder.
  - If Bevy's own occlusion culling (GPU two-phase, if the engine version has it) is measured good enough, the PVS
    stays as a cheap first filter.
  - The new districts are mostly low blocks of one or two storeys behind the core's towers. Their cells see little
    of the core, and the core's cells see little of them.
- **Skyscrapers are cheap far shells.**
  - A tower is one mesh: a box with setbacks and a crown, **300-1,500 triangles**.
  - Windows, mullions, lit windows and the curfew's switch-off wave are a **cel-shader pattern** (a world-space grid
    with a per-tower seed and a curfew uniform), not geometry and not lights.
  - LOD1 at 300 m is a 12-triangle box. Towers cast moon shadows from the LOD1 box.
  - Nothing above z 40 has collision.
  - The 13 far shells outside the bounds are billboards or LOD1 boxes.
  - All towers together stay under **35k triangles**.
- **Night lighting without a light count:**
  - street-lamp pools, shop glow and sign light are **emissive surfaces and ground decals**, not lights;
  - the moon is the only shadowed light (3 cascades to 250 m);
  - interiors get up to 8 unshadowed point lights per cell, drawn only with their cell, plus one shadowed light in the
    Exchange and one in the Hall;
  - the curfew's colour change is a global tint uniform on the emissive materials (one value, no per-light work);
  - the two searchlights are unshadowed spot lights.
- **Which interiors load.** Only the eight deep buildings, the two market halls and the open units have interiors.
  - A building's **ground floor** (lobby, shops) draws when the camera is within 60 m or its PVS says so. At night,
    lit lobby glass is seen from the street.
  - **Upper floors** draw only from inside the building, from a Skyway bridge into it, or within 25 m of a window you
    can see through.
  - **Shuttered units** have no interior: a shutter face. **Sealed lobbies** are a lit, dressed glass box 6 m deep
    with a flat back. **The tenements' boarded flats** are a facade with lit and dark window cards.
  - The **metro and the Treasury** draw only from their own cells and the stairs into them.
- **Draw calls.**
  - `map_perf.ron`'s merge (32 m cells, per material), as on Landfall Valley, which took 41,516 kit meshes down to
    3,523.
  - Doors, shutters, bollards, the trains, the **buses** and other movers stay out of the merge (they move).
  - Street props are **instanced per type** (cars, barriers, lamps, trees, bollards, stalls, lorries: about 3,500
    instances).
  - Target: **at most 2,000 draws in the worst view** (the square from the Larkspur terrace), shadows included.
- **Triangle budget** (a starting point to measure):

| Part | Triangles |
|---|---|
| Streets, pavements, kerbs, the square, the Embankment, lamp decals | 170k |
| Building shells (podiums, shophouses, tenements, the sealed blocks) | 480k |
| Towers and the far skyline | 35k |
| The civic buildings' shells (Exchange vault, Hall dome) | 120k |
| Interiors (eight buildings, two market halls, open shops, metro), drawn by cell | 1.1 M in the map, **at most 250k in a view** |
| Street props (instanced), the three buses | 560k |
| Interior props | 600k in the map, at most 150k in a view |
| Trees, planters, gardens | 90k |
| **Total in the map / in view at once** | **about 3.2 M / at most 1.1 M** |

- **Glass:** one transparent mesh per facade run. Lobby glass and the Skyway are a flat tint with a fresnel rim (no
  refraction). The Exchange's vault is one mesh. Budget: **60 transparent draws** in a view.
- **Collision:** about 3,800 brushes on the existing `BrushGrid` broadphase. Towers collide only to z 40. The buses
  are three moving boxes (a body and a roof each).
- **Network:** the cycle movers, the curfew and the buses cost nothing. The lifts, the Skyport and the VAULT CARD send
  one record each.
- **Data:**
  - a `map_perf.ron` entry `"charter_cross"` like Landfall Valley's (`merge: Some((cell_m: 32.0, settle_frames: 30,
    timeout_s: 120.0, enabled: true))`, `drop_kit_lights: true`);
  - a new `cells` table in `charter_cross.ron`. This is a request: the runtime cell switch is new code (section 14).

## 14. Build plan

### Code and builder data: the split

The rule: **what is big, moves, or must be exact for collision and timing is code (driven by data); what is
dressing, cover and loot is builder data**. That way the street fill, the shops and the loot can be iterated in the
game (F8) or through an agent's proposal, with no rebuild (DIRECTION_LOG 55).

| Part | How | Where |
|---|---|---|
| **The ground**: streets, kerbs, pavements, the square, the Saltmarket street, the Embankment's step, the river, the Cut, bounds, the z 40 ceiling | Code, from the layout data | `vetf_sim::maps::new_maps::charter_cross` reading `assets/data/new_maps/charter_cross.ron` |
| **The block grid**: every building's footprint, height and kind; the towers; the far shells | Code generates them from the data (`BUILDINGS`, `TOWERS` and `SKYLINE_RING` from `layout.py`, moved to RON) | the same; the art in `val_etf::new_maps::charter_cross` |
| **The big shells of enterable buildings**: walls, floors, stair cores, door and window openings, the atrium voids, the Exchange's vault, the Hall's dome, Wren Court's galleries, the car park decks, the Fit-Out frame, the market halls, the garage, the Coldline's halls | Code (`FloorPlan`, `WallDef`, `Opening` from `maps/mod.rs`), from a list of floors for each building in the RON | the same |
| **The underground**: the metro box, platforms, tunnels and screen doors, the Treasury, the Watch tunnel | Code | the same |
| **The Overline viaduct and stations, the Skyway bridges** | Code (exact heights, carried riders) | the same |
| **Everything that moves**: the curfew's doors, shutters, gates, bollards and the Treasury door; the Overline and metro trains; the lifts; the cradle; the Skyport taxi; **the three buses** | Code, as `scripted_at` movers from the RON (ids, positions, times, the bus routes and stops) | `charter_cross.ron`: `curfew`, `movers`, `buses`, `switches` |
| **Night light**: the window-band shader with its seed and curfew wave, the emissive tint uniform, the lamp decals | Code (shader and one uniform), placed from data | `lighting.ron` profile `charter_cross_night`; the lamps' places are builder data |
| **Which shop units are open, curfew-shuttered or shut** | Data: one state per unit id in the RON | `charter_cross.ron` `shops` (the builder can flip one) |
| **Street fill and cover**: the Queue (cars, buses, luggage), barricade lines, the Watch's vans, the slewed bus, the parked crane, the lorries, skips, kiosks, planters, street lamps, benches, bus shelters, trees, parcel lockers, the Saltmarket's stalls | **Builder data**: prop instances and blockout pieces | `assets/maps/charter_cross/placements.proposal.ron` (agents), which the user accepts into `placements.ron` |
| **Cover blockouts** in the square, on the roofs, in the car park and the yards | Builder data: `box`, `wall`, `ramp`, `wedge` with paints | the same |
| **Shop, office, hotel, flat and stall interiors**: counters, shelves, desks, partitions, beds, tables | Builder data: blockout pieces (`box`, `wall`, `stairs`) with paints, and props from the catalogue | the same |
| **Loot spots and groups, the places of containers** | Builder data (the LOOT tab) | `assets/maps/charter_cross/loot.ron` |
| **Spawns for TDM, FFA and the FRONTLINE cut-outs** | Builder data | `placements.ron` `spawns` |
| **Ziplines, jet spots, extract volumes, pod zones, the boss's points** | Data in the RON (code reads them) | `charter_cross.ron` |
| **The PVS cells** | Data, made by an offline script from the layout | `charter_cross.ron` `cells` |

The builder must keep the **buses' swept lanes clear**: a placement in a lane is flagged by `builder_check`. This is a
request for a check that reads the routes from the RON.

### Order

| Step | What | Playable result |
|---|---|---|
| 0 | The user's decisions are taken (DIRECTION_LOG 59); the open points in section 15. | |
| 1 | **Blockout of the core from data**: the ground, the block grid as boxes (towers as boxes to z 40), the square, the Exchange and Hall shells, the metro box, Mercer Market's blocks, the Arcade and Lattice podiums; bounds; the spawn zones; the extract volumes as plain zones. The core is **x 228-698, y 150-462**. The districts are flat sealed boxes and bare streets at this step. | Walk the core; check the travel times and the sightlines' blockers. |
| 2 | **The deep buildings' floors**, core first (the Exchange, the Hall and Treasury, the metro, Lattice, the Arcade), then the Larkspur, the Watch House, Wren Court, the car park and the Fit-Out. Stairs; lifts as static stairs first. | Every floor reachable; the falls rule checked. |
| 2b | **The districts**: Cooper Yards, the Saltmarket and Salt Hall, Kiln Works and the Mews, the bus garage, the Coldline, the Boatyard and Chandlers Row. Shop rows and halls from the same kit, one or two floors. | The full 900 × 750 m. |
| 3 | **The curfew** (the signature system): the states of doors, shutters, gates and bollards on the cycle; the screens, the sirens and the light tint; X1's gate; the Treasury's time lock. Tests: every state is a pure function of the tick; nobody can be shut in with no way out; no door crushes anyone. | The seven-minute rhythm. |
| 4 | **Movers and extract kinds**: the Overline, the metro's timetable, the lifts, the cradle, the Skyport, **the three buses** (the route splines, stops, curfew hold, push-never-hurt, riders carried, with the tests listed in M8); `CycleGated`, `Called` and `Ride` in `rules.ron`. | A full PvP raid loop with moving cover. |
| 5 | **Art in ink and cel, at night**: the kit (each brush role in its box), the towers and the lit window shader, the shophouse and tenement modules, the civic buildings, transit and the bus, the new props and the three containers; the `lighting.ron` night profile (moon key, high ambient, emissive tint, decals); the map card (`maps.ron`, body `planet`). | It looks like the map. |
| 6 | **Builder passes** (agents' proposals, the user accepts in F8): the street fill and the Queue, the interiors, the Saltmarket's stalls, the loot spots. Rerun `make_plan.py`'s sightline check when cover moves. | The city dressed; loot worth fighting for. |
| 7 | **Performance**: the PVS script and the runtime cell switch, `map_perf.ron`'s merge, instancing, the budgets above. It is measured before step 6 is finished, not after. | |
| 8 | **PvE** (once `ENEMIES.md`'s machines exist): the Civic Watch groups and THE BAILIFF on the curfew clock. | The machines and the boss. |
| 9 | **FRONTLINE**: the chain in `frontline.ron`, Routes 1 and 2 running, `frontline` on the card. | The second mode. |
| 10 | **A small BR test**: circles, pods, `br_` boxes. | The third mode. |

### Risks

- **Cost.**
  - The map has 364,000 m² of walkable floor and 304 shop units, far more than any map so far.
  - The answers: the core-first order, the builder for interiors, the "a quarter of the shops shut" rule, and districts
    of one or two cheap floors.
- **Draw cost of a lit city.** The PVS, the merge and the emissive-not-lights rule must work before the interiors
  are dressed. Measure at step 1 with stand-in boxes and lamp decals, and again at step 5.
- **Night readability.**
  - Measure the darkest alley in a capture; it must stay above the brightness floor.
  - The user does the playtesting. Capture mode for pictures only.
- **Long street lines.** A street that loses its blockers in a builder pass becomes an 850 m lane. The sightline check
  is in `make_plan.py`; a test in the map's crate should do the same from the placements.
- **Shut-in players.** The curfew must never trap anyone (the inside shutter lift, the wicket, the Arcade's
  underpass). A test walks out of every room the curfew shuts.
- **The buses.**
  - They are the first street movers that meet players on foot everywhere.
  - The push must never shove a player into a wall or under the bus. Test it at every corner and stop.
  - Bots need the bus's pose in their path queries.
- **Riders at speed.** The Overline runs at 14 m/s with riders carried. HOLLOW SUN's trams (6 m/s) and these buses
  (6 m/s) are the first tests of `carry`; build the Overline after them.
- **Bots in a city.** Doors, shutters, stairs, lifts, buses and the curfew's states need a navigation graph with timed
  edges. The route graph in `layout.py` is a seed.

## 15. Decisions

### Decided (DIRECTION_LOG 59)

| # | Question | The user's answer |
|---|---|---|
| 1 | Name | **CHARTER CROSS**, id `charter_cross` |
| 2 | Modes | **Extraction first, FRONTLINE second, a small BR test later** |
| 3 | Size | **Bigger** than 720 × 600 m; the working size is **900 × 750 m (0.68 km²)** "until the user says otherwise" |
| 4 | Enterable buildings | **All eight deep buildings, core first; about 40 % of the shops open** (computed: 42 %) |
| 5 | Time of day | **Night**: the city's lights, signs and windows carry it |
| 6 | Curfew | **Every 7 minutes, 75 s** |
| 7 | Treasury | **Opens only in a curfew or with the VAULT CARD** |
| 8 | Boss | **THE BAILIFF in 35 % of raids** |
| 9 | Skyport | **Once a raid, 4 seats, anyone can board** |
| 10 | Raid | **10 players, 30 minutes** |
| 11 | Buses | **Built now** as moving cover (three loops, section 6 M8) |
| 12 | Ceiling | **z 40, no reachable roof above 24 m** |

### Still open (with a recommendation)

1. **Is 900 × 750 m the size?**
   - Recommended: **yes, for the blockout.** The core is unchanged, and the districts can grow or shrink by a block
     row without touching it.
   - The alternatives:
     - smaller (drop the north band, 900 × 600 m);
     - bigger (another district ring, about 1,100 × 900 m, mostly cheap shop streets).
2. **The long walk from S5 to the Outfall (219 s).**
   - Recommended: **accept it.** The east side has the faster shared extracts (X2 from S6 in 69 s).
   - The alternative: move the Outfall east to Cooper Street's south end (x 125), which saves about 15 s.
3. **The brightness of the night.**
   - Recommended: **the bright night in section 12** (no surface below about 25 % of a lit street, alleys darkest).
   - The alternative: darker, with players' torches. This is not recommended: DIRECTION_LOG 46.
4. **Can players ride inside the buses?**
   - Recommended: **yes, doors open at stops, riders carried.**
   - The alternative: roof only, doors always shut. That is simpler and cheaper to test.
5. **The size of the BR test.**
   - Recommended: **up to 12 solo**, then 16 if it feels empty.
