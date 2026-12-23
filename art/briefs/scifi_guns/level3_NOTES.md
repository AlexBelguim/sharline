# Level 3 guns: base drawings and prompts (2026-12-23)

Level 3 sits just below the orb guns: the best that ordinary engineering can build. No orb, no ring, nothing floats.
`python level3_mock.py` draws `raw/level3_<name>.jpg`; `python level3_prompts.py <name> --seeds 11,12` lets the generator finish them.

Shared look: pale bone shells with a fold line and a stepped edge, gunmetal frame, steel and aged brass working parts in the open,
petrol green rubber only where a hand holds, one amber lamp. Level 2 has closed shells, so the open parts are what says "better".
Ammo: every belt is an endless chain of closed capsules. It looks the same full or empty and goes under a shell at both ends.
Boxes and drums are closed. The lamp only says "on". The game may use none of these to show a count.

- **smg_a, belt round the belly.** The belt runs round the front of a fat round belly; the shoulder loop's lower bar curls up into a grip
  that stands free inside the loop. Against the reference: shell behind the belt instead of in front, belt bulging forward, hollow
  shoulder rest, free grip, feed wheel in a bite, front held by one bracket, hooked rest for the front hand, no scope.
  Moves: belt, feed wheel, coil spring.
- **smg_b, the sea snail.** The belt winds round the body in a slanted spiral between bone bands that get smaller to the front, so it shows
  twice. Against the reference: two bands of belt leaning the other way, no side plate, stepped outline, claw grip in front.
  Closer to the reference than smg_a at the back: its grip is also a strut across the loop. Moves: belt, front collar.
- **heavy, two barrels in turn.** A brass rocking arm joins two barrels, so one kicks back while the other goes forward. From the tan
  reference only the round drum and the hose; no lit strip, no three tubes. Moves: rocking arm, slides, drum crank, belt.
- **sniper, sliding barrel.** The whole barrel slides back on two dampers through a clamp. From the white reference only the patterned
  barrel (ours is a woven round sleeve), a smart sight (ours round-backed) and long calm shells (ours one flowing piece).
  Moves: barrel, dampers, bolt.
- **rifle, the counterweight.** A brass weight runs forward on two rods as the bolt runs back, in an open gallery under one long shell.
  Lower shoulder bar and grip back are one piece, as on smg_a. Moves: bolt, weight, springs.
- **shotgun, bar and wheel.** Pulling the pump drives a toothed bar that turns a wheel in the body; the buffer spring lies open in the
  shoulder part. Moves: pump, bar, wheel, bolt, spring.
- **pistol, folding arms.** Two brass arms in the slide's window fold as it runs back over a fixed barrel. Moves: slide, arms, spring, hammer.

Second three, closer to the pictures Alex pointed at twice. Hard painted metal (`plate` in the script), not bone shells:

- **smg_c** (belt gun picture). Same layout in the same order. Ours: loop of two bars that end in points along the belt, slotted grip
  spine and teal grip, fin-shaped side shell with four level vents, front of slim tube, holed tube and spring tube in one bracket, scope
  wing swept the other way with an eye-shaped opening, hand rest with an upturned tip. Moves: belt, toothed rail, strut, spring.
- **heavy_b** (tan heavy). Ours: grey-blue; the drum is a banded keg lying along the gun, its hose runs forward and back up; one huge
  barrel instead of three tubes; square carrying handle; no lit strip. Moves: recoil cylinder, spring, keg.
- **sniper_b** (white sniper). Ours: raised arrowheads instead of crossed diamonds, a triangle stock that does not join the grip, a
  stepped wedge sight without a screen, stand halfway along, no front sight. Moves: breech cylinder, catch, stand.

Hands: front hand under the rest (smg_a, smg_c, rifle), round the claw (smg_b), on the front grip or top handle (heavy, heavy_b), under the shell
(sniper, sniper_b), on the pump (shotgun).
Not painted yet. Watch for: the generator closing the gap above smg_a's free grip, turning a toothed wheel into a glowing ring,
and pulling the rifle or shotgun towards a gun that exists.

Proportions (Alex, 2026-12-23: "Why so stumpy"): smg_c, heavy_b and sniper_b are drawn through `Long`, which lengthens the front and flattens the body while bolts and holes stay round. Length to height is now about 2.4, 3.1 and 3.4 to 1.
