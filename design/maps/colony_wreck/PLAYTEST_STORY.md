# HULLFALL story rebuild: playtest checklist (2026-12-09)

The rebuild is in commits 9a4592a1, 9d6dbc25 and f3bb7fa1 on main. Tests pass (`vetf_map_hullfall` 34, art 6,
`vetf_maps` 10), and `kit_check hullfall` is clean. What follows can only be checked in play. STORY_LAYOUT.md section
16 lists where the build differs from the layout.

1. **The claim line and the camp.**
   - Lamp stakes and the patrol path run round the scar, out round the crater's far side, and end at the gorge on
     both sides of the Bow.
   - Walk through each of the three gates; the fence either side must not let you through.
   - The machine patrols walk the path, each zone its own half. None should stall at a gate or a dozer cut.
   - Recovery Camp: the yard reads as a working camp, and Z1 and Z3 end in the camp and by the Fire Road.
2. **The forest in stands.**
   - Old stand: 60-90 m between trunks. Rows: long views along a row, short across. Thickets: 10-20 m, bullets pass.
   - Cut blocks (the West Cut, Dish Block) are open on purpose; the Burn is snags and ash.
   - No tree stands within 6 m of a ropeway's line: ride Z1-Z4 and check nothing brushes you.
3. **The nests.** Stand in each and look out.
   - N1 Fire Lookout: shuttered all round with one slit toward the camp. It must not see the whole scar.
   - N2 Ropeway Head, N3 Tail roof hatch, N4 Bow bridge: each sees its slice only.
   - N5 Deer Stand (the watchtower at the Mill Thicket's edge): its eye is in the cab, shuttered north, south and
     west; it sees toward the ring.
   - None sees First Camp (E1) or E5.
4. **The deadman (small place 20).**
   - The winch cable runs from the tractor to the Bow's stern, overhead, and follows the Bow through each settle.
   - In the 20 s before each settle it shivers across its line, most at mid-span. That is the tell. There is no sound
     yet.
   - It must not pass through trees or the Bow at any settle stage.
5. **The 21 small places.** Visit each (STORY_LAYOUT section 7): each should read as its one-line story, give
   cover, and have its loot.
   - Loot: 175 spots in all. Check that the spots in each place can be reached and are not inside its dressing:
     crates at the Ropeway foot, the Bee yard and the Far anchor; a bag in each cab, booth or van; pods at the Pod
     in the pines, the Sunk pod and the Spill; the toolbox at the deadman; ground loot elsewhere.
   - The Bogged log truck is now east of the Burn's lane at (808, 694).
6. **Spawns.** The five Unlinked AI starts and the tarp-camp start (by the footbridge) are clear and away from the
   claim's patrols.
7. **Extracts and the boss.** Unchanged: all should work as before.
8. **Weather.** Clear weather only: fog from 180 m, nothing seen past 520 m. The smoke-down is in the data but does
   nothing in the game yet (see the known gaps).
9. **Terrain.** The berms' three dozer cuts, the Furrow's spoil heaps, the Haul Road's ditches and the West Bank
   washout can all be walked. The fin's skip gouges and the deadman's drag ruts read in the ground.
10. **Look.**
    - The hulls: the plates are now drawn as their faces only (to fit the Bow in its triangle budget). They should
      look as before, with no shimmer on any hull, the Bow included.
    - No flickering faces at the scar's fires or at cabins.

**Known gaps.** These are not built yet:
- the smoke-down's effect (the data and schedule exist; the game has no weather hookup), and river mist and rain;
- the deadman's sound and the settle groan (maps have no audio);
- the Anvil hoist (waits for the switches SW1-SW3);
- the approved lifeboat `hang` and `hoist_mast` pieces are not placed.

Pictures are in `art/mocks/capture/hullfall/hullfall-story/`, and the fly-through is
`art/mocks/maps/hullfall/flythrough.mp4`.
