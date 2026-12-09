# The hauler *Long Patience*: the ship, and the pieces it broke into

**Status: a design and an art-only mock for the user to approve (DIRECTION_LOG 76).** Nothing here has changed the
collision, the routes or the insides of the wreck. After approval the hulls are refitted to it (section 6).

The user: "the hull of the crashed ship and buildings in general should have more realistic shapes now right? the
current hull just looks like a long candybar". Today's wreck is four boxes on one straight line: 44 x 28 m, 30 x 17 m,
30 x 14 m and 32 x 20 m, every one a plain extrusion.

The design is original. No ship from a game or a film was used as a model, and none is named here. What it borrows is
general: a real cargo carrier is a shaped skin round box-like holds, with frames (ribs) between the two; its engines
and its crew sit at opposite ends; it breaks at its thin places.

| File | What it is |
|---|---|
| `SHIP.md` | This document. |
| `game/crates/maps/hullfall/art/src/ship.rs` | The mock: the cross-sections (`RINGS`), the whole ship (`whole`), the pieces as they will lie (`pieces`), and tests that the skin wraps the insides that are built. |
| `ship_mock_job.ron` | The capture job for the pictures below (capture state `ship`: `whole`, `pieces`). |
| `art/mocks/capture/hullfall/hullfall-story/ship_*.png` | The pictures, once the capture server has this commit. |
| `src/render_obj.py` | A Blender look at the same meshes (not the game's renderer), used while the server was down. |

How the whole ship is shot: **beside the map, not on a sheet.** The mock hangs 2.5 km over the map with its nose
east, so a shot of it has only sky and fog behind it. It and the pieces' mock exist only in capture mode's `ship`
state; a raid never shows them.

---

## 1. What kind of ship

*Long Patience* is a colony **bulk hauler** of the 2060s yards: she carried ore and cargo pods between the orbital
yards and the ground ports, and landed on her own belly thrust. Six things make her shape, and each has a job:

1. **The forebody** (the Bow): crew decks and the bridge, as far from the drive as the ship allows. The bridge sits
   under a brow at the very front; below and ahead of it the hull falls away as a windscreen and a blunt **tapering
   prow** with a heat-shield chin.
2. **The neck**: a thin trunk, 16 m across, that keeps the crew away from the cargo. The lifeboats ride in bays along
   it, and two docking collars. It is the ship's weakest place.
3. **The midbody**: two cargo holds end to end, the widest run of the hull apart from the engines. Each hold is a
   30 m box inside a 39 m skin: a flat keel, rounded bilges, straight sides with the hauler's orange band, rounded
   shoulders, and on top a hatch the length of the hold with five door leaves between two coamings. A gantry crane
   rides rails over both hatches. The deck line steps down 3 m from the aft hold to the fore hold.
4. **The coupling ring** between the holds: a heavy frame a metre proud of the skin, with a docking collar on each
   side and an **outrigger** each side carrying a **lift pod** (a 36 m nacelle, the belly thrust for landing).
5. **The waist**: a bare spine trunk with six ball tanks (three a side, 12.8 m across) in an open cage of longerons.
   The ship's second weak place, and the one full of fuel.
6. **The engine block** (the Tail): the biggest piece, 51 m across and 41 m deep, with three bells in a row at its
   stern (12.4 m across the lip), a tall swept **drive fin** on its back and a drive vane on each flank. Two smaller
   drive fins stand on the forebody's shoulders.

Under all of it runs **the keel**, a box girder from the engine block to the forebody. The ribs are ring frames every
4.25 m; they show wherever the skin is torn.

Colours are the built wreck's: hull white, slate below the chine, the orange band, grey decks, dark steel bells.

## 2. The silhouette

From the side, nose right: a low blunt prow, the bridge's brow (the forebody's top is 26 m above its keel), the dip
of the neck (15 m deep), the long midbody rising in a step to Hold Aft (25 m deep) with the crane over it, the cage
of ball tanks, then the engine block standing 16 m higher than anything else, and the drive fin 21 m over that.

From above: a taper, a 39 m shoulder, a 16 m neck, a 39 m body with the two lift pods standing 48 m out either side
at the ring, an 18 m trunk between two rows of balls, and a 51 m block with two vanes and three bells.

## 3. Dimensions

X runs from the nozzles' exit plane (0) to the nose (540). z is up from the holds' tank top. "Inside" is what is built
today and must fit inside the skin (the test `the_skin_wraps_the_built_insides` checks every corner).

| Part | X (m) | Length | Beam (skin) | Keel to top | Inside it today |
|---|---|---|---|---|---|
| Bells | 0-20 | 20 | 3 x 12.4 | | the Tail's three throats |
| Engine block | 20-95 | 75 | 51 | -8 to 33.5 (41.5) | the Tail: 75 x 44, -4 to 28 |
| Its fore shoulder | 95-112 | 17 | 51 to 18 | | |
| Waist (spine trunk, six tanks, cage) | 112-165 | 53 | 18 trunk, 44 over the tanks | -5 to 15 | nothing: it burst |
| Shoulder | 165-185 | 20 | 18 to 39 | | |
| Hold Aft | 185-270 | 85 | 39 | -4.5 to 20.5 (25) | Hold Aft: 85 x 30, -1.2 to 17 |
| Coupling ring | 270-284 | 14 | 42, 96 over the lift pods | -5 to 21.5 | the Spine Gap (14 m) |
| Hold Fore | 284-369 | 85 | 39 | -4.5 to 17.5 (22) | Hold Fore: 85 x 30, -1.2 to 14 |
| Shoulder | 369-386 | 17 | 39 to 16 | | |
| Neck | 386-422 | 36 | 16 | -4 to 11 (15) | nothing: it tore |
| Collar | 422-432 | 10 | 16 to 39 | | |
| Forebody | 432-522 | 90 | 39, tapering to 29 from X 500 | -5.5 to 20.5 (26) | the Bow: 90 x 32 x 20 |
| Prow | 522-540 | 18 | 29 to 6 | falls from 20.5 to 8 | new, 18 m past the Bow's nose plate |
| **Overall** | **0-540** | **540** | **51 (96 over the pods)** | **41.5, 63 to the fin's tip** | |

Fins: the drive fin 44 m at the root and 21.7 m tall; the two flank vanes 14 m out; the two fore fins 10 m out (one
is the fin already standing in the north-west woods, 10 m tall as built).

The ship is 540 m long and the scar 650 m, so the pieces lie almost where they were along the hull: what is missing
between them (the waist, 90 m with its shoulders; the neck, 63 m with its collars) is what the Ember Field and the
Furrow are.

## 4. Where it broke

| Break | At X | Why there | What it left |
|---|---|---|---|
| 1. The waist | 95-185 | Thin trunk, heavy block behind it, full tanks. It went at the first touch. | The Tail stopped early (s 30-105). The tanks burst and burned: **the Ember Field**. Three tank shells, a length of the cage and the crane's jib lie in it. |
| 2. The coupling ring | 270-284 | The holds rolled different amounts (8 and 18 degrees) and the ring's bolts sheared. | **The Spine Gap.** The ring stayed on Hold Aft; its upper arc stands over the gap. The port outrigger is wrenched up with its lift pod still on; the starboard pod was thrown onto the south-east berm. |
| 3. The neck | 369-432 | The thinnest place, and the forebody ploughed on after the holds stopped. | **The Furrow.** The neck lies across it on its side, half buried, both ends torn; its keel is the keel spar; one lifeboat fired on the way down (the Lifeboat in the south woods). |
| 4. Small parts | | | The port fore fin sheared as the bow slewed and skipped into the north-west woods (built). The drive fin's top third went at the first touch (the Shear's antenna blade). |

## 5. The pieces as they will lie

Each is a different part of the ship, with a different cross-section, size and attitude. "Turn" is how far it is
turned off the scar's line, counter-clockwise seen from above; the roll is to the south-east as built.

| Piece | Part of the ship | Size (skin) | Attitude | Ends and damage |
|---|---|---|---|---|
| **The Tail** | bells, engine block, torn shoulder | 109 x 51 x 41 m | roll 6, **turn -8** (tail slewed out) | Stern whole. Fore shoulder torn back 15 m to bare frames, two bent longerons reaching on. Drive fin snapped to a stump, the low vane folded against the flank, the low flank stove in. |
| **Hold Aft** | shoulder stub, hold, the coupling ring | 105 x 39 (42 at the ring) x 25 m | roll 8, **turn +4** | Aft end torn back 12 m. Hatch: three of five leaves gone, the hold open to the sky under them. Port outrigger wrenched up 24 degrees with its lift pod. A buckle in the low flank. |
| **Hold Fore** | hold, torn shoulder | 97 x 39 x 22 m | roll 18, **turn -6, nose down 2.5** | Lower and flatter than Hold Aft. Fore end torn open 11.5 m onto the Furrow, hatch nearly all gone, the low flank stove in 3 m along 30 m. |
| **The Bow** | collar stub, forebody, prow | 116 x 39 x 26 m | nose down 10 degrees on the rim, more with each settle (as built) | Aft end torn back 9 m. The prow hangs over the gorge, dented. Port fore fin a stub, starboard whole. Bridge glass part gone. |
| **The neck** (thrown) | the neck | 34 x 16 x 15 m | turned 37 degrees across the Furrow, on its side (roll 34), **half buried** | Both ends torn. A docking collar and one lifeboat still on its upper flank. |
| **Tank shells** (thrown, three) | the waist's tanks | 12.8 m | one whole on its side, one burst open, one a dome half in the ground | In the Ember Field, by the fires. |
| **The cage** (thrown) | the waist's longerons | 30 x 14 m | lying across the Ember Field | |
| **A lift pod** (thrown) | the starboard outrigger's pod | 36 x 9 m | on the south-east berm beside the Spine Gap, nose in the earth | |
| **The ring's arc** | the coupling ring's top | 42 m across | standing over the Spine Gap | The spine ramp passes under it. |
| The fore fin, the Lifeboat, the crane's jib | | | as built | |

## 6. What the refit would change (after approval; nothing is changed yet)

The plan wraps the insides that are built, so most decks, stairs and routes stay.

1. **Skins.** Each hull's outside becomes its skin: the bilges, shoulders and keel stand 2 to 5 m outside today's
   walls, with frames in the space between (seen at every breach and torn end). Collision gets the skin's faces as
   sloped brushes; the top decks stay walkable (the hatch coamings and the shoulders are under 32 degrees where a
   route crosses them, steeper elsewhere and marked as not walkable).
2. **Open hatches.** Already the built "split top deck": no change to the walk.
3. **The Bow's bridge.** The prow's taper trims the bridge's two front corners (its side walls come in from 16 m to
   about 13.5 m at the windows) and adds 18 m of prow ahead of the nose plate, with collision. Check: the prow's tip
   stays 5 m clear of the gorge's west cliff after the third settle.
4. **Turns.** The Tail -8, Hold Aft +4, Hold Fore -6 and 2.5 nose-down, each about its own middle, so every hull
   stays in today's scar. Everything built in a hull's frame turns with it. What must follow by hand: the spine
   ramp's ends, the dressing beside the hulls (the cutting station, the ropeway's loading stage, the junction), loot
   spots given in map coordinates, the nav and reach tests, the capture cameras.
5. **New pieces with collision:** the neck in the Furrow (cover, and a climb), three tank shells and the cage in the
   Ember Field, the lift pod on the berm, the ring's arc, the wrenched outrigger (not a route).
6. **The Tail's smoke** gets its own column from the torn shoulder.

## 7. Questions for the user

1. **The ship's shape:** is this the ship? Anything to add, drop or exaggerate (a taller bridge, bigger bells, wings)?
2. **Proportion.** She is 540 m long and 51 m wide, because the four built insides stand end to end. The lift pods,
   fins and the engine block break the bar, but she is still a long ship. Is that right for a bulk hauler, or should
   she read stubbier (that means shortening or dropping a hold)?
3. **The turns** (section 6.4): turn the hulls off the line as proposed, or keep them parallel and let only the scar
   curve?
4. **The thrown pieces:** all of them, or fewer? The neck in the Furrow changes that fight the most.
5. **Colours:** keep hull white, slate and the orange band?
