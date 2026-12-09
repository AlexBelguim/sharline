# Campaign playtest 1: NIGHT SHIFT (1-1) on Harbour Yard

The first playable slice of the campaign (CAMPAIGN.md 7.7, steps 1-5): one mission, co-op for one to four players,
hosted from inside the game like any match. Step 6 (tuning) waits for this playtest: every number below is in
`game/assets/data/campaign/` and can be changed without a rebuild (the game reads the data folder first).

## How to play it

### Solo

From the command line (from `game/`):

```
cargo run -p val_etf -- --host harbour_yard --mode campaign --mission c1_night_shift
```

`--mission` alone also picks the campaign. `--difficulty standard|hard|iron` sets the difficulty (STANDARD by default).
The lobby opens: the left column is your squad, the right one is the mission's card (PELL's briefing, who is out
there, the LOANER kit, your record). The host's settings panel has MISSION and DIFFICULTY. Press START MATCH.

From the menus: HOST GAME (or the ship console's PLAY), pick Harbour Yard, pick CAMPAIGN as the mode, CREATE LOBBY.

### With friends

Host as above (HOST GAME, or `--host` with the usual invite / LAN options). Friends join the lobby as for any match;
everyone is on the squad (no team switch). Up to four players (`campaign.ron` `players`). A friend who joins after the
start drops in by pod next to the squad. ADD BOT in the lobby adds a squad bot (it follows the bots' usual brain, not
the objectives).

## What happens (the mission's beats)

1. **The drop.** Everyone falls in a pod onto the west strip at dusk (4 s, the camera rides the pod). PELL talks you in.
2. **The console.** Reach the north-west gatehouse, then hold F at the crane console for 6 s (a hit interrupts it).
3. **The crane.** Call the crane at the console (F), and hold the zone under it while it moves the orange box two waves
   come (from the yard and the east strip). SPARE (the scratchy voice) speaks up here.
4. **The manifest.** CARRY the manifest from the box to the beam pad on the north quay: the carrier is slower, has no
   jetpack and holds its sidearm. Two optional INTEL items lie around (the bill of lading at the quay's east end, the
   crane log in the warehouse); F takes them.
5. **The pad.** The pad warms for 60 s while a squad frame is near it (it pauses when nobody is). A wave comes, then
   the FOREMAN (a lead with a health bar) with two guards.
6. **Out.** When the pad is ready, step on it: each frame on it beams up. When all are up, the mission is won; the
   debrief shows for 20 s, then everyone is back in the lobby. A wipe goes back to the last checkpoint (STANDARD,
   HARD) or fails the mission (IRON).

Deaths: a downed frame comes back by pod next to a living squad member after 15 s (STANDARD), 25 s (HARD, 3 frames
each), never on IRON. The screen says "FRAME DOWN · A NEW POD IS ON ITS WAY" and the camera watches a squad mate.

## Dev keys (the host only, during the mission)

- **Ctrl+Shift+C**: call the yard crane now (the three stop scripts in turn: west, middle, east). The crane art and its
  collision follow; the yard trucks stay away while the mission has the crane.
- **Ctrl+Shift+K**: down every enemy standing (to get past a wave).

## What to check (CAMPAIGN.md 8)

- NIGHT SHIFT: is calling the crane and holding under it fun, or a wait? Does the box move read as "the crane did
  something for us"?
- Are the objectives clear without reading the tracker? Do you find the console, the box, the pad? (The compass, the
  world pins and the minimap rings mark the live objectives in crane yellow; optional ones in grey.)
- Is the carry too slow or too punishing (sidearm only)? `objectives.ron` `carry.move_mult` (0.8).
- Is the 60 s warm-up the right length for a final fight? `objectives.ron` `defend.warm_s`.
- Solo against a squad of four: does the wave scaling hold? `campaign.ron` `scaling.per_extra_player`.
- Do the radio lines get read during fights, or missed? (`radio.ron`; each line types out under the speaker's glyph.)
- The pods: do the drop and the respawn pod read? Does anyone land somewhere silly?
- The dusk light (`lighting.ron` `harbour_dusk`): readable? Too dark?
- The debrief and the lobby afterwards: does the record on the mission card update (`campaign.ron` in your config
  folder)?

## Known limits of this slice

- Enemies are seat bots on team B with their role's gun and health (CAMPAIGN.md 5: until NPC frames exist). Their
  per-role skill and the difficulty's enemy damage multiplier are not applied yet (they play at the lobby's BOT SKILL).
- Everyone wears the LOANER kit (no own gear in the campaign yet). MAG CHECK stays the estimate unless the host sets
  EXACT (off by default).
- The console and the beam pad are drawn from the harbour kit's parts on their collision boxes: stand-ins for the art
  session to model properly. The pod is a simple shape-built can.
- The radio's glyph blips without a sound (no blip sound file yet).
- Two-client co-op has not been tried by an agent (no live runs): please check a friend's view of the pods, the HUD and
  the end.
- The host's ESC RESTART MATCH does not restart the mission (BACK TO LOBBY ends it cleanly).
