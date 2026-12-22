# val etf: project guide for Claude sessions

A stylized extraction-shooter prototype. It combines Escape-from-Tarkov-style gear decisions, Valorant-like
visuals and gunplay, and Apex-like movement (sprint, slide, jetpack, ziplines). The target is a playable
slice: a gun range with aim training, a loadout menu, a Valorant/EFT-style HUD with per-zone health, and a
small team deathmatch map. Multiplayer is host-and-join: the user hosts from inside the game and friends join.

## Read these first
- `art/DIRECTION_LOG.md`: the user's decisions. They override everything else.
- `art/STYLE_GUIDE.md`: the art bible. It covers axes and handedness (front = −Y, a character's or shooter's
  RIGHT = −X), palette, budgets and tools.
- `art/WEAPON_MODULAR_SPEC.md`: modular weapons, socket names and rail standard.
- `art/HALO_SHIELD_SPEC.md`: the old halo shield's look. Only its four colours still hold (white, blue, violet, gold);
  the shield is DIRECTION_LOG 83 now, see the note at its top.
- `design/`: game design for the slice (systems + netcode GDD, maps, UI). Its numbers are the source of truth
  for gameplay.

## Hard rules
- **No exact ammo counters anywhere**, on guns or in the HUD. Players mag-check for an estimate. One user-approved
  exception (DIRECTION_LOG 18): an optional setting (a host match setting in TDM/FFA, a personal toggle on the
  range; off by default) shows a permanent exact ammo counter on the HUD and in the mag-check popup.
- Armor is one body shield run on liquid fuel (DIRECTION_LOG 83): hits burn the fuel down and only
  vials refill it, through a small infill port on the forearm; empty means no shield. The grade (I to IV) is how much
  pressure the robot holds, and any frame can have any grade; characters have no built-in armor
  tiers. How much fuel is left is only ever told to its owner.
- No halo is shown above players (DIRECTION_LOG 42). Players read an enemy's shield from the shield flash when they
  hit. The SCAN (hold the crosshair on them for about a second) is switched off for now (DIRECTION_LOG 45,
  `frames.ron` `scan.enabled`).
- Original designs only. Never copy assets, code or maps from other games.

## Engine and tech
- **Rust + Bevy**, code-first with no editor. Game code lives in `game/` (a Cargo workspace).
- Crates: `vetf_sim` (the deterministic sim), `vetf_net`, `val_etf` (the game binary), `vetf_art` (the shared art
  kit), and each new map as two crates, `game/crates/maps/<map>/sim` and `.../art` (`vetf_map_<map>`,
  `vetf_map_<map>_art`), registered through `vetf_maps` and the game's `new_maps`. Map work builds and tests with
  `-p vetf_map_<map>` or `-p vetf_map_<map>_art` (game/DESIGN_DELTAS.md 105, "Crate layout").
- Assets are exported from Blender as glTF (`.glb`, Z-up in Blender, Y-up in glTF). Weapons attach through
  named socket nodes (`*_SOCKET_*`). Characters use UE5 mannequin bone names.
- Netcode: a listen server, where the host is server and player at once. The design doc names the chosen
  crate and model.

## Who owns what
- `game/`: Rust/Bevy code. Cloud sessions work here, on their own branch, and open a PR.
- `art/`, `assets/`, `tools/`, `design/`: owned by the local session, because it has the GPU, ComfyUI
  (Krea2 / TRELLIS) and Blender. Cloud sessions must not edit these. If a code task needs an asset change,
  say so in the PR description.
- Large binaries (`.glb`, `.blend`, `.fbx`) are stored in Git LFS.

## Conventions
- Keep `cargo build` and `cargo test` green. Add tests for gameplay math (damage, recoil, movement curves,
  shield and health flow) and for netcode serialization.
- Every gameplay number lives in data (RON or TOML in `game/assets/data/`), not hard-coded, so it can be tuned.
- Commit messages: imperative, with a short scope prefix (e.g. `movement: add slide boost`).
- Several agents often share this working tree and its index. Commit only your own paths, named on the command line:
  `git commit -m "..." -- <path> <path>` (it commits those paths whatever else is staged). Never a bare `git commit`
  after `git add`, which sweeps in other agents' staged files.
