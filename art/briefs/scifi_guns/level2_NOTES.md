# Level 2 guns: drawings and prompts, second round (2026-12-23)

The step right above today's guns. Alex on the first round (`level2_mock.py`): too simple, not refined. The second round is `level2_mock2.py`:
`python level2_mock2.py [name ...] [--sheet out.jpg]` draws `raw/level2b_<name>.jpg` and prints each gun's length to height;
`python level2_prompts.py rifle_b sight_4x ...` paints them. Nothing of this round is painted yet, and Alex has not seen it.

**All six:** upper shells in off-white, second shells in warm grey, over a dark frame; flat faces with crisp narrow chamfers; rods, blocks and latches
show only in the gaps. **Below level 3:** no belts, gears, lamps or open workings. **Ammo:** magazines and the box are closed; no window, no count.
A small blank plate on each gun keeps room for the maker's mark (added on the 3D model).

Length to height, magazine and legs left out (in brackets: with its sight): rifle 6.2 (5.0), sniper 8.3 (6.4), machine gun 5.5 (4.7),
shotgun 6.5 (5.1), SMG 4.1 (3.4), pistol 2.3 (2.0).

**NORTHLIGHT ORDNANCE: long precise wedges, vermilion band that leans forward across all layers**
- **Rifle.** A dart: all undersides climb to the nose; a rod shows between two front shells. Moves: charging handle in its slot, ejection cover,
  trigger, safety, magazine and catch.
- **Sniper.** Two long wedges slide past each other; the stock is open below, with a flat rest far forward for the second hand.
  Moves: bolt, cheek rest on two posts, trigger, safety, magazine.

**VESPER ARMS: light, low, swept back, a thin mustard flash along the flank**
- **SMG.** The magazine sits behind the grip, so the gun stays short; swept hand stop, cut-out at the back. Moves: charging handle, ejection cover,
  trigger, safety, magazine and catch.
- **Pistol.** Low slide with an open top, fixed front block, a grip that leans far back. Moves: slide, trigger, safety, slide catch, magazine.

**GRANITE ARMS CO.: thick blocks with cut corners, six-sided bolts, a broad upright moss band**
- **Shotgun.** Barrel over tube, slotted guard, long pump. Moves: pump, ejection cover, trigger, safety, loading gate below.
- **Machine gun.** Closed box under the body, bridge handle low enough to look over. Moves: top cover (hinge plate), box, charging handle, two legs,
  trigger, safety.

**Sights** (drawn large, and small on the guns): `sight_dot` Vesper, open window under a swept fin, on the SMG and pistol; `sight_2x` Granite, low block with a
lens roof, on the shotgun and machine gun; `sight_4x` Northlight, zoom ring with a thumb lever, on the rifle; `sight_8x` Northlight, a shell at each end
and a bare tube between, on the sniper. Each has clamping feet and turning knobs.

**Watch for in the paintings:** fine detail turning to mush at the sights, a window or cartridges at a magazine, a glowing stripe, letters on the blank
plate, a shorter barrel. If the outline drifts, raise `--boost` to 2.
