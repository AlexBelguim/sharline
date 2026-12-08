# Harbour Yard: layout

A team deathmatch and free-for-all map on the ocean moon: the colony's container port. Its play space is code-built
(`game/crates/vetf_sim/src/maps/harbour_yard.rs`), and it is the first map finished in the **ink and cel** style
(see "Art" below). Its card is in `game/assets/data/maps.ron` (tag NEW), its minimap in
`game/assets/maps/harbour_yard/` (`make_minimaps -- harbour_yard`), and its card art is `game/assets/ui/maps/harbour_yard.jpg`.

![minimap](../../../game/assets/maps/harbour_yard/minimap.png)

## Size

The play area is 105 m × 70 m, about twice Showhome v3's TDM area (76 m × 47 m): 7,350 m² against 3,580 m². That
suits 4v4 to 6v6 (card cap 12). Team A spawns on the west edge and team B on the east edge, about 90 m apart. The
map is mirrored about x = 52.5, so neither side has an advantage.

Design frame: x = east, y = north, z = up, in metres, with the origin at the site's south-west corner.

## Three lanes

| Lane | Where | Feel |
|---|---|---|
| **North: the quay** | y 50-62, along the water | Long and open. Low cover only (bollards, jersey barriers, pallets, a forklift, two 20 ft boxes). The rifle and DMR lane. A clip on the quay edge stops anyone falling in. |
| **Middle: the container yard** | y 22-50 | Tight alleys between stacks one to three high. Short sightlines, lots of corners. The SMG and shotgun lane. |
| **South: the warehouse** | y 4-17, plus the alley behind it (y 0-4) | Close quarters indoors: roller doors at both gable ends, racks, a crate pile in the middle, and a storage deck (mezzanine) in each back corner, 3.3 m up, reached by an open steel stair. Side doors open front and back, so the flank alley behind the shed connects to the yard. |

## The middle: the gantry crane

A yellow gantry crane straddles the middle of the yard (at rest its legs stand at x 46/59, y 20/49). Its beams form a walkable ring
11 m up. This is the map's **high ground**. It sees into every lane, but it is exposed from all of them.

**The crane works during the match** (DIRECTION_LOG 48 and 49). The whole gantry drives east-west on its rails
between three stops: 12 m west of the axis, on the axis, and 12 m east. Each stop has its own 20 ft box (teal west,
orange in the middle, blue east), which the crane shifts between two spots north-south under it:

| Stop | Gantry middle (x) | Box spots (y of the box's middle) |
|---|---|---|
| West | 40.5 | 29.0 and 38.0 |
| Middle | 52.5 | 39.6 and 46.2 (north of the tower) |
| East | 64.5 | 29.0 and 38.0 |

It visits them middle, west, middle, east, and round again, so each box is moved twice and the loop (about 6.6
minutes) comes back to where it started. At each stop it waits 6 s, lowers the spreader onto the box, latches, lifts
it until it hangs 7 m up (clear of heads), runs the trolley to the other spot, lowers it, lets go and hoists clear
before the gantry drives on. So the cover in the west, middle and east lanes changes during a match, one at a time.

- The legs, beams, trolley, cab, spreader and all three boxes are collision that moves
  (`vetf_sim::maps::harbour_yard::crane`). Where they are depends only on the match's tick, so the host and every
  client agree without sending anything.
- **A player standing on the gantry rides it**: on the beams, the trolley or a box, the crane carries them along as it
  drives (`CollisionWorld::carry`). A player on a hung box rides it up, too.
- A player standing where a box or a leg comes is pushed out to the side.
- The crane runs on real rails (a base plate, a web and a head, clipped down along their length) set in a strip
  of the concrete, and every one of the six box spots has its bay outline on the ground.

The only way up is by jetpack. Climb the loading ramp onto the one-high step (y 26-31), go up the three-high red stack
(7.8 m), then jet up the last 3.2 m to the beams. Nobody gets there for free. The crane's legs are thin (1.2 m), so they
give little cover.

## Spawns

Each team has eight spawn points in a tinted strip on its own edge (x 1-11, y 20-50). Two container stacks (a 40 ft
and a 20 ft, two high) screen the strip from long looks down the yard, with gaps to leave by. A gatehouse in each
north corner covers the spawn's quay side.

## Steps up the stacks

Single 20 ft boxes sit on top of some stacks (`WEST_TOPS`, mirrored), so a player can climb the yard step by step with
short jets and get a look over the alleys. All containers are steel (`Phys::MetalHeavy`): bullets don't go through.

## Art: ink and cel

The art is built in code at load time (`game/crates/val_etf/src/harbour/`), with no Blender files or textures:

- `kit.rs` models every part of the play space. The layout tags each visible brush with a `Role` (`harbour_yard_art()`),
  and the kit draws that role inside exactly that box. So art and collision can't drift apart: the test
  `every_piece_stays_in_its_box` checks it, and `every_drawn_brush_has_a_piece_of_art` in vetf_sim checks the tags.
  It also paints the ground markings: container bays, the quay line, crane rails, zebra crossings, the spawn zones
  (team-coloured outline and hatching), and the shed's walkways.
- `surroundings.rs` builds everything outside the fence, none of it reachable: the rest of the port (two quay cranes,
  a container ship at the berth, stacked yards, straddle carriers, floodlights), a second ship out at sea, the town
  sheds and trucks to the south, the hills, and the sea with breakwaters, a lighthouse, buoys and islands. A test
  checks that nothing in it stands inside the site.
- `mesh.rs` holds the flat-shaded mesh builder. Every paint is one merged mesh.
- `water.rs` (`assets/shaders/harbour_water.wgsl`) is the sea. It reads the depth under it, so it turns shallow and
  clear over the quay's foot, the hulls and the shoals. It draws a foam line where it meets them and drifting
  ripple lines on top. It needs the depth prepass that STYLIZED OUTLINES turns on; without it the sea is plain deep
  water with ripples.
- `sky.rs` (`assets/shaders/harbour_sky.wgsl`) is a painted sky dome that follows the view. It runs from the fog's
  colour on the horizon to a deeper blue overhead in soft steps, with a sun disc and halo and drifting two-tone
  clouds with an outline.
- `cranes.rs` animates the two quay cranes beyond the fence. Each one moves two boxes between the ship and trucks on
  the quay, on a loop of about two and a half minutes. Each crane has two trucks (`traffic.rs`): one comes up empty,
  waits under the crane, takes a box off the ship and drives off with it round the terminal; the other brings a box
  round for the crane to load aboard. Their loops through the terminal's lanes are nested, both clockwise, so they
  never cross, and a test checks that no truck touches another, a crane's bogie or a yard stack. The trucks are a
  tractor and a trailer that bend at the fifth wheel. More trucks drive the public road south of the fence. All of it
  is scenery only: no collision and no networking, so each player's cranes and trucks run on their own clock.
- `cranes.rs` also draws the yard crane's moving parts. Each part comes from the same function as its collision
  (`crane::pose`, at the current tick), and a test checks that each part is drawn inside its collision box. The
  gantry itself runs on rails east-west, across its girders.
- The forklift by each gatehouse is two collision boxes: the truck up to its guard, and a low box in front for the
  forks and the pallet on them. That way there is no invisible wall over the forks.
- The warehouse stairs are open steel stairs. Their collision is a sloped slab 0.35 m thick, not a solid wedge, so
  there is head room under the top end. The decks stand on two posts each, and the posts have collision.
- **No flicker.** Paints that lie flat on others (the ground markings, the spawn hatching, trims on a steel deck, door
  hinges) sit on layers (`Paint::layer`): each layer is lifted a few millimetres and drawn with a depth bias. The test
  `no_faces_flicker` checks the whole map (and the moving parts at several moments) for two faces of one layer sharing
  a plane.
- The cel shader tints the light warm in the sun and cool in the shade. It makes faces turned up a little lighter
  and darkens walls toward the ground. The numbers are in `harbour_art.ron` `cel`.
- The warehouse is an interior volume (`assets/data/interiors.ron` `harbour_yard`). Inside, its own warmer, dimmer
  sky light takes over. The roof has holes under the skylights, so the sun falls in patches on the floor.
- The material is `assets/shaders/cel.wgsl`. It is Bevy's normal PBR lighting, with the light banded into flat steps.
  Its numbers, and the warehouse lamps', are in `assets/data/harbour_art.ron`. The outlines are the game's ink pass:
  Settings > VIDEO > STYLIZED OUTLINES has to be on.
- TEXTURE STYLE does not change this map: it has no textures. The lighting styles do change it.
- It has no lighting entry of its own. It uses `lighting.ron`'s `default` (the BRIGHT sun from the south).
- Not done yet: a VIBRANT / ORIGINAL (textured) version of the same kit. The user set it aside for later.

## Ideas for later

- An extended map built round this one for a moving-front mode: `design/maps/harbour_front/LAYOUT.md` and
  `design/systems/FRONTLINE.md` (proposals, not decided; DIRECTION_LOG 49).
- No ziplines. A zipline from each spawn's gatehouse roof to the crane could be a later test if the crane is too hard
  to reach.

## What to watch in playtests

- The working crane: is the moving cover fun or just annoying? Is riding the gantry fun, or does it throw your aim?
  Does anyone get stuck when a box or a leg comes at them?

- Is the crane too strong (it sees everything) or too weak (nobody bothers to go up)?
- Does the quay lane get used, or is the yard always faster?
- Can anyone see into a spawn from across the map? The screen stacks should stop that.
- The warehouse: do its two entrances per end make it a death trap or a good flank?
