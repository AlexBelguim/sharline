# The hauler *Long Patience*: the ship, and the pieces it broke into

**Status: round 2 of a design and an art-only mock for the user to approve (DIRECTION_LOG 76).** Nothing here has
changed the collision, the routes or the insides of the wreck. After approval the hulls are refitted to it
(section 6).

The user: "the hull of the crashed ship and buildings in general should have more realistic shapes now right? the
current hull just looks like a long candybar". Today's wreck is four boxes on one straight line: 44 x 28 m, 30 x 17 m,
30 x 14 m and 32 x 20 m, every one a plain extrusion.

The design is original. No ship from a game or a film was used as a model, and none is named here. What it borrows is
general: a real cargo carrier is a shaped skin round box-like holds, with frames (ribs) between the two; its engines
and its crew sit at opposite ends; it breaks at its thin places.

| File | What it is |
|---|---|
| `SHIP.md` | This document. |
| `game/crates/maps/hullfall/art/src/ship.rs` | The mock: the cross-sections (`RINGS`), the whole ship (`whole`), the pieces as they will lie (`pieces`), and tests that the skin wraps the insides that are built and that the hull is shaped (`the_ship_is_one_shaped_hull`). |
| `ship_mock_job.ron` | The capture job for the pictures (capture state `ship`: `whole`, `pieces`). |
| `art/mocks/capture/hullfall/ship_mock/ship_*.png` | The pictures. |
| `src/render_obj.py` | A Blender look at the same meshes (not the game's renderer), used between server builds. |

How the whole ship is shot: **beside the map, not on a sheet.** The mock hangs 2.5 km over the map with its nose
east, so a shot of it has only sky and fog behind it. It and the pieces' mock exist only in capture mode's `ship`
state; a raid never shows them.

## Round 1, and what the user answered

The user saw round 1's side, stern, top and pieces pictures and answered three questions.

| Question | Answer | What round 2 does |
|---|---|---|
| Shape | **"Bulkier, more shaped"** | The ship is 480 m long (was 540) and 60 m across the holds (was 39): 8 to 1, not 14 to 1. The neck is 16 m long (was 36) and the waist 28 m (was 53); the skin fairs between the parts, so she reads as one hull. Every cross-section changes along its part: a deep belly keel that is deepest under the coupling ring, a rounded bilge, sides that lean in to the shoulder (tumblehome), a boat-tailed engine block, a dorsal housing that falls from the engine block to the holds. No part is a constant prism. The sides carry ribs, a chine strake, a shoulder strake, hard points and cargo doors. The engine block has radiators and intakes on its flanks and bigger bells. |
| On the ground | **"Turned, with thrown pieces"** | Section 6.4's turns, and every thrown piece including the neck in the Furrow. |
| Colours | **"Keep, more wear"** | Hull white, slate and the orange band stay. The pieces are scorched black by their torn ends, sooted in tongues that hang down from the top, and scraped to bare metal and rust round the girth where each slid. Every piece keeps enough of the band to be the ship's. |

---

## 1. What kind of ship

*Long Patience* is a colony **bulk hauler** of the 2060s yards: she carried ore and cargo pods between the orbital
yards and the ground ports, and landed on her own belly thrust. Six things make her shape, and each has a job:

1. **The forebody** (the Bow): crew decks and the bridge, as far from the drive as the ship allows. The bridge sits
   under a brow at the very front; below and ahead of it the hull falls away as a windscreen and a blunt **tapering
   prow** with a heat-shield chin.
2. **The neck**: a short stout trunk, 28 m across, between the cargo and the crew. A docking collar and the lifeboat
   bays are on it. The hull's fairings run onto it from both sides, so it is a waist in the outline, not a stick.
   It is still the ship's weakest place.
3. **The midbody**: two cargo holds end to end, the fattest part of the ship. Each hold is a 30 m box inside a skin
   up to 60 m across: a deep **belly keel** (15 m below the tank top under the coupling ring, rising toward both
   ends), a rounded bilge, sides that lean in from the chine to the shoulder with the hauler's orange band, a rounded
   shoulder, and on top a hatch the length of the hold with five door leaves between two coamings. Two cargo doors
   stand in each side. A gantry crane rides rails over both hatches. The deck line steps down 3 m from the aft hold
   to the fore hold. The space between the hold's box and the skin is wing tanks and frames.
4. **The coupling ring** between the holds: a heavy frame proud of the skin, the widest and deepest section of the
   ship, with an **outrigger** each side carrying a **lift pod** (the belly thrust for landing).
5. **The waist**: a spine trunk under a dorsal housing, with four ball tanks (two a side) in an open cage of
   longerons. The ship's second weak place, and the one full of fuel.
6. **The engine block** (the Tail): the tallest piece, 53 m across and 42 m deep, boat-tailed to its stern, with
   three bells in a row (16 m across the lip), a tall swept **drive fin** on its back, two **radiator panels** on
   struts on each flank and an intake on each shoulder. Two smaller drive fins stand on the forebody's sides.

The ribs are ring frames every 4.25 m; they show as trim on the sides and bare wherever the skin is torn. The decks'
edges and two webs show across every torn end.

Colours are the built wreck's: hull white, slate below the chine, the orange band, grey decks, dark steel bells, and
slate-blue radiators with orange headers.

## 2. The silhouette

From the side, nose right: a low blunt prow, the bridge's brow, a shallow dip at the neck, the long midbody with its
belly hanging deepest amidships and the crane over the aft hatch, the dorsal housing climbing over the tanks, then the
engine block standing 10 m higher than the holds, and the drive fin 22 m over that.

From above: a pointed taper, a 42 m forebody with a fin each side, a 28 m neck, a body that swells to 60 m at the ring
with the two lift pods standing out either side, a 24 m trunk between two pairs of balls, and a 53 m block with four
radiators and three bells.

## 3. Dimensions

X runs from the nozzles' exit plane (0) to the nose (480). z is up from the holds' tank top. "Inside" is what is built
today and must fit inside the skin (the test `the_skin_wraps_the_built_insides` checks every corner).

| Part | X (m) | Length | Beam (skin) | Keel to top | Inside it today |
|---|---|---|---|---|---|
| Bells | 0-20 | 20 | 3 x 16 | | the Tail's three throats |
| Engine block | 20-95 | 75 | 51 to 53 | -9.5 to 32.5 (42) | the Tail: 75 x 44, -4 to 28 |
| Fairing | 95-108 | 13 | 53 to 24 | | |
| Waist (trunk, dorsal housing, four tanks, cage) | 108-136 | 28 | 24 trunk, 51 over the tanks | -11.5 to 29, falling to 24 | nothing: it burst |
| Fairing | 136-150 | 14 | 24 to 50 | | |
| Hold Aft | 150-235 | 85 | 50 to 60 | -12.5 at its aft end, -15 at the ring, to 22.5 (37.5) | Hold Aft: 85 x 30, -1.2 to 17 |
| Coupling ring | 235-249 | 14 | 63, about 106 over the lift pods | -15.5 to 23.5 (39) | the Spine Gap (14 m) |
| Hold Fore | 249-334 | 85 | 60 to 48 | -15 at the ring, -11.5 at its fore end, to 19.5 | Hold Fore: 85 x 30, -1.2 to 14 |
| Fairing | 334-346 | 12 | 48 to 28 | | |
| Neck | 346-362 | 16 | 28 | -9.5 to 18 (27.5) | nothing: it tore |
| Fairing | 362-372 | 10 | 28 to 42 | | |
| Forebody | 372-462 | 90 | 42, tapering to 29 from X 425 | -8 to 20.5 (28.5) | the Bow: 90 x 32 x 20 |
| Prow | 462-480 | 18 | 29 to 6 | falls from 20.5 to 8 | new, 18 m past the Bow's nose plate |
| **Overall** | **0-480** | **480** | **63 (about 106 over the pods)** | **48 from the keel's lowest to the block's top, 70 to the fin's tip** | |

The ship is 480 m long and the scar 650 m. The pieces lie where the built hulls lie, so they are further apart on
the ground than they were on the ship: the Tail stopped early and the Bow ploughed on. What is missing between them
(the waist and its fairings, 55 m; the neck and its fairings, 38 m) is what the Ember Field and the Furrow are.

## 4. Where it broke

| Break | At X | Why there | What it left |
|---|---|---|---|
| 1. The waist | 95-150 | Thin trunk, heavy block behind it, full tanks. It went at the first touch. | The Tail stopped early (s 30-105). The tanks burst and burned: **the Ember Field**. Three tank shells, a length of the cage and the crane's jib lie in it. |
| 2. The coupling ring | 235-249 | The holds rolled different amounts (8 and 18 degrees) and the ring's bolts sheared. | **The Spine Gap.** The ring stayed on Hold Aft; its upper arc stands over the gap. The port outrigger is wrenched up with its lift pod still on; the starboard pod was thrown onto the south-east berm. |
| 3. The neck | 334-372 | The thinnest place, and the forebody ploughed on after the holds stopped. | **The Furrow.** The neck lies across it on its side, half buried, both ends torn; one lifeboat fired on the way down (the Lifeboat in the south woods). |
| 4. Small parts | | | The port fore fin sheared as the bow slewed and skipped into the north-west woods (built). The drive fin's top third went at the first touch (the Shear's antenna blade). The radiators on the low flank were crushed under the Tail. |

## 5. The pieces as they will lie

Each is a different part of the ship, with a different cross-section, size and attitude. "Turn" is how far it is
turned off the scar's line, counter-clockwise seen from above; the roll is to the south-east as built.

| Piece | Part of the ship | Size (skin) | Attitude | Ends and damage |
|---|---|---|---|---|
| **The Tail** | bells, engine block, torn fairing | 106 x 53 x 42 m | roll 6, **turn -8** (tail slewed out) | Stern whole: the three bells and the fin's stump show from astern. Fore end torn back to bare frames, two bent longerons reaching on. Of the high flank's radiators one is whole and one hangs bent; a low one is folded against the hull. The low flank is stove in and scraped. The band is nearly whole here: the fire was ahead of it. |
| **Hold Aft** | fairing stub, hold, the coupling ring | 103 x 60 (63 at the ring) x 37.5 m | roll 8, **turn +4** | Aft end torn back and burnt. Hatch: three of five leaves gone, the hold open to the sky under them. Port outrigger wrenched up with its lift pod. A buckle in the low flank, the bilge scraped. |
| **Hold Fore** | hold, torn fairing | 97 x 60 x 34.5 m | roll 18, **turn -6, nose down 2.5** | Lower and flatter than Hold Aft. Fore end torn open onto the Furrow, hatch nearly all gone, the low flank stove in 3 m along 30 m. |
| **The Bow** | fairing stub, forebody, prow | 116 x 42 x 28.5 m | nose down 10 degrees on the rim, more with each settle (as built) | Aft end torn back. The prow hangs over the gorge, dented. Port fore fin a stub, starboard whole. Bridge glass part gone. Its whole belly is scraped. |
| **The neck** (thrown) | the neck | 33 x 28 x 27.5 m | turned 37 degrees across the Furrow, on its side (roll 34), **half buried** | Both ends torn. A docking collar still on its upper flank. |
| **Tank shells** (thrown, three) | the waist's tanks | 12.8 m | one whole on its side, one burst open, one a dome half in the ground | In the Ember Field, by the fires. |
| **The cage** (thrown) | the waist's longerons | 30 x 14 m | lying across the Ember Field | |
| **A lift pod** (thrown) | the starboard outrigger's pod | 36 x 9 m | on the south-east berm beside the Spine Gap, nose in the earth | |
| **The ring's arc** | the coupling ring's top | 63 m across | standing over the Spine Gap | The spine ramp passes under it. |
| The fore fin, the Lifeboat, the crane's jib | | | as built | |

## 6. What the refit would change (after approval; nothing is changed yet)

The plan wraps the insides that are built, so most decks, stairs and routes stay.

1. **Skins.** Each hull's outside becomes its skin. Round the Tail and the Bow the skin stands 3 to 5 m outside
   today's walls. Round the holds it stands up to 15 m outside each side wall and up to 14 m below the tank top: that
   space is wing tanks and frames, closed, seen at every breach and torn end. Collision gets the skin's faces as
   sloped brushes; the top decks stay walkable (the hatch coamings and the shoulders are under 32 degrees where a
   route crosses them, steeper elsewhere and marked as not walkable). The scar's floor is cut deeper under the holds
   to take the belly, or the belly is drawn crushed flat where it lies: to be decided at the refit, by what the
   routes along the hulls' feet need.
2. **Open hatches.** Already the built "split top deck": no change to the walk.
3. **The Bow's bridge.** The prow's taper trims the bridge's two front corners (its side walls come in from 16 m to
   about 13.5 m at the windows) and adds 18 m of prow ahead of the nose plate, with collision. Check: the prow's tip
   stays 5 m clear of the gorge's west cliff after the third settle.
4. **Turns.** The Tail -8, Hold Aft +4, Hold Fore -6 and 2.5 nose-down, each about its own middle. The scar's line
   follows them with a stronger S than today's (13 m and 10 m of swing read as nearly straight from the air), and its
   width varies more: wide gouges at the impacts, pinched between. Everything built in a hull's frame turns with it.
   What must follow by hand: the spine ramp's ends, the dressing beside the hulls (the cutting station, the ropeway's
   loading stage, the junction), loot spots given in map coordinates, the nav and reach tests, the capture cameras.
5. **New pieces with collision:** the neck in the Furrow (cover, and a climb), three tank shells and the cage in the
   Ember Field, the lift pod on the berm, the ring's arc, the wrenched outrigger (not a route).
6. **The Tail's smoke** gets its own column from the torn fore end.
7. **No slab ramps.** The keel spar slab in the Furrow, the spine ramp and the bell floors become gangways, fallen
   plating and the hulls' own torn structure.

## 7. Open after round 2

1. **Is she bulky and shaped enough now?** She is still a long ship (8 to 1), because the four built insides stand
   end to end and each is 75 to 90 m long. Stubbier than this means shortening or dropping a hold.
2. **The wing space round the holds** (section 6.1): closed tanks and frames, or should a hold's inside be widened
   into it later (a bigger refit)?
