# HULLFALL: switching the ship's power on (proposal, 2026-12-23)

Alex, 2026-12-23: "the ship is crashed so the lights should be off and maybe a player can turn them on to unlock certain
areas and other players then know where they are?" This is the proposal for that "maybe". Nothing here is built yet, and
every number is a starting value that will live in data.

**The rule:** the ship is dark. Each section has one orange power board with one lever. Throwing it lights that section
and opens what only opens with power, and tells everyone on the map which section it was. You trade being hidden for loot.

| Section | Where the lever is | What it opens | What it costs you |
|---|---|---|---|
| Hub | the clinic's back room | the shops' shutters, the lift to the upper deck | the windows light up, seen from the whole scar |
| Cryo, block C | beside the Well | the block doors to B and D, and the pod lifts: call a sealed pod down and open it | the lift takes about 20 s, sounds its bell, and everyone in the block sees which pod is coming |
| Storage | the loadmaster's cage | the cold hold, the secure cage (best loot) | the hold's siren, for as long as the door moves |
| Cockpit | behind the captain's seat | the flight recorder's safe | the nose's beacon blinks above the trees |

**What the others notice**
- Heard by everyone: one long horn from that section, coming from its direction.
- Seen by everyone outside: light in the section's windows and tears. No marker on the map or the HUD.
- Inside: the lamps come on one after the other, away from the lever, so the player there is still ahead of the light.

**Rules**
- Every section can be crossed and left without power. Power opens the better loot, never the only way out.
- The lever takes 4 s to pull. Anybody can push it back up, which puts the section dark again; doors that opened stay open.
- A section's fuse can be shot out or pulled: the lights go, and the lever does nothing until a fuse is put back.
- A powered section runs for 5 minutes on what is left in its batteries, then goes dark by itself.

**How a pod moves** (picture: `art/mocks/capture/hullfall/cryo_block/how_a_pod_moves.jpg`)
1. Boarding, on the deck below: you lie down in the pod, it closes and cools.
2. A lid in the deck opens between the lift's rails, and the pod comes up between the lift's two masts.
3. The lift slides it into its cell feet first, where power and coolant plug in at the back.
4. Waking is the same way down, to the Waking room beside Boarding.
5. With no power, the hatch in the pod's head end opens by hand, and a ladder rolls along every wall to reach it.

So a player without power can climb and open hatches one by one, quietly. With power the lift brings the sealed ones,
which hold more, down to the deck, loudly.

**How it is built:** Harbour Front's blackout (`claude/project-thread-o1mrya`, `power.rs`) already has districts, a
switch each, lamps that go out from the switch outwards, and one small record that the host and every client read. The
ship uses the same, with a script that switches on as well as the one that cuts. New work: the lever a player pulls, the
powered doors, and the horn.

**The horn's reach:** everyone on the map hears it, for now. The reach will be a number in the data, so it can be cut to a
distance later if Alex prefers that.

## Built so far (2026-12-23)

- Numbers: `game/assets/data/new_maps/hullfall_power.ron`. Rules: `vetf_map_hullfall::power`, from the raid's switch log.
- Six levers: hub (clinic), blocks B, C (with the deck under it) and D, store, nose (cockpit and crew decks). The tail has none.
- A throw lights the section for 5 minutes; a second throw darkens it. Locks open 6 s after the first throw and stay open.
- Behind locks: sealed pods in the cryo blocks, the store's cage, two safes in the hub, the flight recorder's safe.
- Everyone on the map hears the horn and can tell where it came from (`assets/maps/hullfall/horn.py` made the sound).
- Not built: moving doors, shutters and pod lifts, the store's own siren, the nose beacon, taking the fuse, and the exits
  that want a fuel cell, the Listener awake, no backpack or a key.
