# Orb heavy: what the game would need (notes, nothing built)

Alex, 2026-12-23: "the heavy one should maybe be a bigger bulky one you cary lik a low to the floor? next to you and is a laser?"
The look comes first. This list is for the step after Alex picks a painting. Everything under "Proposal" waits for a yes.

## What the game already has
- **A beam gun.** The Lanternfish (`lf3_lanternfish` in `weapons.ron`) is `cls: energy`, hits at once, and does its damage in
  20 pulses a second. Its beam, sound and cell can be the base.
- **A slow, heavy gun.** The Pelican (`mg60_pelican`) has the slower walk, slow aiming and slow reload.

## What is new
| Piece | Needs |
|---|---|
| Carry pose | Both hands low at the right hip: one on the top handle, one on the rear grip. New first-person pose, new third-person pose for standing, walking, sprinting, sliding and the jetpack |
| Model size | About 1.2 m long. Check it doesn't cut into the legs, the floor when crouched, or walls and door frames |
| Aiming | No shoulder aim. The aim key does something else (below), and the sight has to work without raising the gun |
| Beam | One steady beam from the lens to the hit point. It starts at the hip while the player looks from the eyes, so near walls the beam must bend to the real hit point, or stop at the wall |
| Orb as fuel | Shots left can't show as a number (hard rule). The orb's glow shrinks and flickers when it runs low |
| Reload | The claws or the ring open, the old orb drops, the new one floats in |
| Other players | They must see the beam, where it comes from, and the wind-up before it, so it can be dodged |
| Inventory | Bigger than any gun today (Pelican: 6x2). It does not fold |

## Proposal
- **Sight:** a holo ring projected in front of the player's eyes while the gun is out, at the point where the beam will hit. It also
  shows the beam's reach. No glass on the gun.
- **Aim key:** plants the feet and narrows the beam. More damage and reach, but almost no walking.
- **Wind-up:** about half a second of glow and sound before the beam starts, then it burns as long as the trigger is held.
- **Drawbacks:** slowest walk of all guns, no sprint while firing, long reload, very big in the backpack.

## Clashes to settle
- The earlier plan gave the heavy a shot that pulls everything in (WELL). A laser replaces it, unless the aim key does the pull.
- The shotgun was a pushing wave (RIPPLE). Alex now wants a burst of many bullets at once, so the wave goes too.
- The Lanternfish is today's beam gun. The heavy must feel different: slow and huge against light and quick.
