# SKYFOOT: the story pass, a playtest checklist

What to look for in the first playtest of SKYFOOT after the story layout was built (STORY_LAYOUT.md, its as-built
notes in section 14). Agents did not play it. The unit tests and `kit_check` cover what code can check. This list
covers what needs a person.

## Getting around

1. **Town to plateau.** Ride the Shift Incline up from Spindle (400-406, 290-330). Board in the foot's 15 s wait.
   The car rises for 12 s, waits 15 s at the head and comes back down. Check:
   - that you stay on the deck all the way;
   - that you step off flush at both ends;
   - whether the stair beside it is slow enough that the car is worth waiting for.
2. **The Camp Hoist** (150-156, 360-400) is stuck two thirds of the way up, with drums on its deck. Climb its stair.
   Check:
   - whether the car's deck works as a ledge to jet from;
   - whether the drums read as a stuck load rather than as clutter.
3. **The Rim Road** (536, 30 to 165): drive or run its 135 m shelf. Is it too long a walk in the open below the
   centre's terrace?
4. **The ribbon's chute** (422, 307-330): walk down the fallen ribbon from the memorial to the lower terrace, then
   walk back up. Check:
   - whether it reads as the ribbon, not a ramp;
   - whether 32 degrees feels walkable going up.
5. **The Camp Wash and the culvert** (104-132, 404-742). Walk down the wash and through the pipe under the West Road.
   Is the wash a real hidden twin of the road, or is it seen from everywhere?

## Seeing and being seen

6. **The haze** is now about 320 m (fog 90 to 360 m). Check:
   - whether a frame is still readable at 250-300 m on the open plateau;
   - whether the far side of the site is too washed out;
   - whether the Line and the mesas still sit well in it.
7. **N1, the tower's ops deck** (+30) is shuttered west and north and sees east and south. The roof is closed: a
   chained gate stops the fire stair at +30. Is the deck still worth holding?
8. **N7, the rim hide** (240, 408): a tarp behind the pushed-down rim fence. Does it see the depot yard and the street
   x 226-236, and nothing else? Does the open plateau behind it feel exposed enough?
9. **The spoil bank** (386-390, 562-712, 6 m): does it stop the west from seeing the anchor's north side at ground
   level?

## Reading the places

10. **The 22 small places.** Walk the routes. Each one should tell its story at 10 m without a label:
    - the flat tyre;
    - Datum Zero;
    - the culvert squat;
    - the batch plant;
    - the tip;
    - the dropped haul;
    - the trench (no cut yet);
    - the fishing spot;
    - the pump house;
    - the Last Queue;
    - Shore Gate;
    - the Drift (are its dunes cover, and can you walk up them from the west?);
    - the runaway wagon;
    - the Stand;
    - the low-loader;
    - the salvage camp;
    - the Plaza stop;
    - the memorial;
    - the cordon;
    - the bus that stopped;
    - the allotments;
    - the clubhouse.

    Note which ones read as random props.
11. **The spacing.** Do the routes feel like open ground between readable things (60-90 m, 120 m in the named open
    zones), or like the old crate scatter? Is any stretch too bare? The test is in
    `story_tests::every_route_passes_something_every_90_m`, and its reach of 30 m off the route is a guess.
12. **Spindle's terraces.** The home lots are joined across their side streets. Check:
    - whether the streets left read as alleys;
    - whether the town is too maze-like or too closed;
    - whether the four crushed lots under the ribbon read as crushed.
13. **The camp.** It has 24 cabins and 32 empty pads with their hydrants and call posts. Does the pad field read as
    "the cabins were craned away"?

## Loot and fights

14. **Small places' loot.** About 60 spots in the small places, with L3 at the Stand, the salvage camp and the pump
    house's cell rack. The duffels by the dead frames are their kit. Check:
    - whether loot still pulls players along the routes now that the route crates are gone;
    - whether the three L3 places are worth a detour.
15. **The Processional** is still the one killzone. Is it still crossable with smoke and timing?
16. **Drop zones.** From each of D1-D8, check that the first thing to reach is 60-100 m away (STORY_LAYOUT 9.1).

## The terrain pass (DIRECTION_LOG 74, STORY_LAYOUT 14.6)

17. **The Rim's edge.** Walk the lip on the plateau from the hoist's head to the Rim Road's head, then the foot
    under it. Check:
    - that the rock you see is the rock you hit: no invisible wall in front of the face, no gap you sink into at
      its foot or at a spur;
    - that nothing lets you climb the face (the scree stops at 31 degrees; the fallen blocks are no stair);
    - that the scree is walkable up to the face everywhere, and that sliding down it feels right.
18. **The Rim Road.** Walk and drive it both ways. Is the bench wide enough, is its foot at the Low Road smooth, and
    does the bank's west side read as a slope you may walk but would not choose?
19. **The lifts.** Ride the Shift Incline up and down standing still and walking in the car; walk its stairs; cross
    its track on the scree rib on foot. Nothing should catch a frame at the bed's edges.
20. **The open desert.** Cross the West Flat, the new west strip up to the camp, the East Strip and the South
    Plateau. Check:
    - whether the swells give the cover the plan wants (a crouched frame hidden in a hollow at 80 m) without
      killing the long lanes of STORY_LAYOUT 6.2;
    - that every road, drop zone and small place stands level and nothing floats or sinks at a flat's edge;
    - that the wash's banks can still be climbed where they could.
21. **Triangles.** Anywhere the ground folds (the bank, the ribs, the talus, the wash), look for a sawtooth of
    light or colour along the fold. There should be none; the zigzag beside the incline is its stair's shadow.

## Known stand-ins (they will change)

A few pieces the story asked for still stand in as other pieces: boulders as the kit's mossy `rock`, sheds as site
cabins, the cargo walker as a hound wreck. Spindle keeps its own buildings until `building_shell` exists. STORY_LAYOUT.md 14.3 lists them all. Judge the layout,
not these pieces.
