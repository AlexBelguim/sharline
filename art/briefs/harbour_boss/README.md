# THE STEVEDORE and its dockers: the look (proposal, 2026-12-22)

Status: **the dockers are liked, the boss direction is picked (A Hook), its grounded version waits for Alex.** Nothing is
modelled. Behaviour, guards and loot are in `design/systems/ENEMIES.md` C2.

**2026-12-22, Alex:** "the dockers seem great but the bosses seem like abit over the top, this one seems like the closed to
something feasable", on `boss_kill.jpg`. So the boss is the biggest of the dockers' gang, not a giant mech:
`boss_grounded.jpg` (1 is recommended). About **2.3 m** instead of 2.9 m, human proportions made heavier, a hook the size of
his head, one amber lamp for a face. This replaces the size and the hook of `boss_options.jpg` and `boss_kill.jpg` below.
At 2.3 m he fits the yard shed's 3.0 m doors, and the freight shed's 2.4 m back door only just.

Alex on the HOUND the same day: enemies match the white frame's level of quality, not its style. So: bare graphite
steel, yellow and rust paint, patches; no ivory, no round orange knee discs.

Alex's ask: the harbour boss and its minions "need to be modeld at the same vissual fidelity" as the white frame
(DIRECTION_LOG 79-82), and the tutorial may end with the boss killing the player.

## Pictures
- `boss_options.jpg`: A Hook (recommended), B Crane, C Container.
- `boss_kill.jpg`: A at the end of the tutorial, hook arm out.
- `dockers.jpg`: the lasher, the tallyman, the winchman.
- `_src/paint.py` holds the prompts (Krea2, seeds in the file names); `raw/` is not committed.

## The boss
| | A Hook | B Crane | C Container |
|---|---|---|---|
| Read at a distance | One huge hook arm, chain over the shoulder | A crane walking | A wall of container steel |
| The chain hook attack | The arm is the weapon, so the wind-up is clear | Hook hangs from the boom, slower to read | Hook is held in the fist |
| Risk | Uneven arms need their own animations | The boom hits ceilings, and lattice costs triangles | Hides the white frame's kind of joint detail |

- **Size:** about 2.9 m, against 1.7 m for the white frame. ENEMIES C2's prompt says 1.9 m, which would not be imposing.
  At 2.9 m it only just fits the yard shed's 3.0 m doors and does not fit the freight shed's 2.4 m back door.
- **Head:** in the model, one round amber work lamp under the hard hat. The pictures still paint two eyes and a jaw.
- **Boss part (for `SHIP_WORKSHOP.md`):** the glowing amber cylinder caged in its chest. Working name **WINCH CORE**.
- The lettering in the pictures is noise; real stencils are drawn for the model.

## The dockers
Three on the white frame's skeleton, so they can use its animations and hold the guns: the same body with different
packs, heads and plates. Lasher (chain and lashing bars), tallyman (hard hat, tally marks), winchman (heavier, cable
winch, machine gun). They carry the game's own guns, not the painted ones.

## Building them, once picked
- `robot_lib.py`'s kit and paint, with painted detail sheets and a relief map like A1's (`a1_sheets.py`), in new files.
  A1's files, HOUND and SKITTER belong to another thread.
- The boss needs its own proportions, hitboxes and animations (walk, hook wind-up, throw, drag, kill). The kill is seen
  up close, so the hook, the head and the chest get the most texture.
