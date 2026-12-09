# RIMEWELL story rebuild: playtest checklist (2026-12-09)

The rebuild is in commits 19b0a9b9 to cecbfc26 on main. Tests pass (`vetf_map_rimewell` 53, art 12, `vetf_maps` 10,
capture 34), and `kit_check rimewell` is clean. What follows can only be checked in play.

1. **Pier Lift.**
   - With the power off, it stands at the bottom and the gates at the top are shut.
   - Throw the breaker to FULL. A horn sounds, then it cycles: 18 s open, 12 s travel.
   - Ride it from the ice up to the apron.
   - Cut the power while it is moving: it finishes that leg and stays there.
   - The 16 m headframe should be visible from across the map.
2. **Slump Hoist.**
   - It starts at the top, and a bell rings.
   - The cage door stays shut while it moves, and the gate at the foot stays shut while the cage is up.
   - **Join as a client** and check that both lifts move the same as on the host. This is not covered by any test.
3. **Cat Barn Loft.**
   - Go up the outside west stair, through the door and along the catwalk.
   - Visit the crew room (lockers, a duffel bag) and the office (window facing east).
   - Come down the inside stair into the hall.
   - The south roller door must not be blocked by the Z1 zipline platform.
4. **Snowcat train.**
   - Stand on the spine road 30 m west of the Cat Barn stop. The train leaves after 25 s: it should push you aside, never pass through you.
   - Stand on a sledge's load and ride one leg.
   - It should bend cleanly round the Shore Gate corner and hit nothing on the loop.
5. **Old Hatch.**
   - From the north side of Drift Line bank 2, walk down the trench and through the door. The secure box is inside.
   - From the south, only the vent pipe and the hatch tower should show.
6. **Extracts.**
   - All six work.
   - X6, the Cliff Relay (on the ledge east of the slump), works only with ICE SPIKES and cannot be reached by the hoist.
7. **Sniper nests N1-N9.**
   - Each can be stood on, and none sees X1 or X2.
   - Check N2 in particular (the knoll ledge, with Z1 off) and N8 (the plane's tail).
8. **Crevasse field.** Black flags run along every crevasse and orange ones mark the snow bridges. The Strain Camp is at its edge.
9. **Routes.**
   - The Cut, at the snowcat's grade.
   - The Gully.
   - The East Slump: down at a run, up with three jetpack bursts.
   - Z1, from the knoll to the barn yard.
10. **Look.**
    - From above, the wind streaks read as a grain in the snow, not as speckle.
    - Road strips join cleanly at the corners.
    - No placeholder pieces anywhere.

11. **The gates.**
    - Assay Gate: walk through the scanner arch, the foot lane between the boom and the concrete barrier. Its lamps
      face whoever arrives from the spine. The fence either side must not let you through.
    - Crew Gate: the notice board stands outside by the lamp, the boot-brush rack inside against the fence. Neither
      should be in the turnstile's way.
12. **The train at its stop.** At the start of a raid it stands at the Cat Barn stop on the spine for 25 s (its
    pieces are placed there now, no longer on a siding).

**Known gaps.** This is not built yet:
- the Cat Barn's gantry crane with a snowcat hanging from it.

Pictures are in `art/mocks/capture/rimewell/rimewell-story/`, and the fly-through is `art/mocks/maps/rimewell/flythrough.mp4`.
