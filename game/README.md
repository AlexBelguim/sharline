# SHARD/LINE: game code (`game/`)

Rust 1.91+ + Bevy 0.19 + lightyear 0.30, as chosen in `design/systems` (network diagram). It is a host-and-join
listen server: whoever hosts runs the server and plays in the same process, and friends join through Iroh or direct UDP.

![main menu](screenshots/main_menu.png)

## Build and run

```sh
cd game
cargo run --release -p val_etf          # the ship (the menu)
cargo test --workspace                  # gameplay math, design-data sync, netcode serialization
```

Linux needs the usual Bevy packages: `libasound2-dev libudev-dev libxkbcommon-dev libwayland-dev`.

### The ship (the menu)
The menu is Rain's spaceship (DIRECTION_LOG 22-23, `art/briefs/ship_hub/LAYOUT.md`, DESIGN_DELTAS 73 and 75). The game opens
in the pilot seat looking out of the canopy at the planet, its moons and the twin suns, with no UI; after 8 s idle
a faint **ESC** hint fades in (`hub.ron` `boot.esc_hint_delay_s`, 0 = never).

- **Walking:** a move key stands Rain up; she walks and sprints the ship (no jump, slide or jetpack, no weapon). The
  mouse looks around (seated too, within limits).
- **Stations (F):** the flight console (PLAY, and Rain sits in the pilot seat), the comms console (FRIENDS), the
  ship's log (HISTORY), the locker (LOADOUT, third person on the mirror pad), the bunk (SETTINGS); the co-pilot
  seat, the sofa and the stools only sit. The F prompt names the station.
- **The ship console:** one UI with a navbar: **PLAY · LOADOUT · FRIENDS · HISTORY · SETTINGS · QUIT**, drawn on the
  ship's own screens (PLAY on the pilot console, FRIENDS on comms, HISTORY on the log, LOADOUT on the locker door,
  SETTINGS by the bunk); the camera reads the screen and the mouse clicks on it. A navbar pick moves the camera to
  that tab's screen. **Esc anywhere in the ship** opens it (at a station: that one; elsewhere the last tab's screen,
  the pilot console first); Esc again or **ESC CLOSE** closes it. **Q / E** switch tabs, ↑↓ / ←→ / Enter / Tab move
  inside. In a match Esc is still the in-match menu. With the greybox ship the console draws over the view.
- **PLAY:** the star map (the big planet and four moons), the map cards of the picked body (thumbnail, modes,
  seats; **WIP**, **TEST** and **INCOMING** tags), a **MODE** picker that only offers the map's modes (TDM, FFA,
  SKYSHOT, LAUNCHERS, the gun range), and **CREATE LOBBY** (**LAUNCH** for the range). The side panel is **HOST**
  (lobby name, who can join incl. Friends only, max players, tick and snapshot rates, port, password) or **JOIN**
  (an `SL1-...` invite or `ip:port`, PASTE, RECENT). Maps, bodies and modes are data: `data/maps.ron` plus any
  `data/maps_*.ron` (e.g. `maps_wervik.ron`). SKYSHOT and LAUNCHERS open the lobby on their variant.
- **LOADOUT:** the player card (**EDIT NAME**: 3-16 letters, digits, spaces, `-`, `_`, `.`; the loadout as the picked
  mode takes it, its points against that mode's total) and **EDIT LOADOUT** (the Loadout screen).
- **FRIENDS / HISTORY:** COMMS' panels in the console (F7 still opens COMMS anywhere). **SETTINGS:** a card per
  Settings tab. **QUIT:** quit to desktop after a second click.
- **Lobby = the host's ship:** while a match is in its lobby everyone is in the host's ship, walking (the host in the
  pilot seat, guests on the aisle's pads); the pilot console (or Esc) opens the lobby (Esc closes it again), comms
  FRIENDS, the log HISTORY, the locker the Loadout, the bunk Settings.
- **Launch:** START MATCH (or joining a match, the range) plays the drop-pod shot instead of a loading screen: the
  ship and the pod leaving its belly from outside, then inside the pod falling through the clouds (at least 3.4 s,
  longer while the map loads, with a small progress mark). After the match you are back in the ship.
- **The ship's art** is `assets/maps/ship/ship_interior.glb` with `sockets.json` and `collision.json` (see
  `../assets/maps/ship/README.md`); `assets/maps/ship/ship_greybox.ron` stands in if they are missing.
- **Free-for-all:** everyone against everyone, first to 25 kills (`ffa` in `rules.ron`). No teams and no SWITCH
  TEAM; every other player is an enemy (enemy colour on bodies and in the kill feed). You spawn on either side, at
  a point far from living enemies (with a little randomness). The HUD shows your kills against the leader's; the
  scoreboard is one list sorted by kills. The most kills wins (tie: fewer deaths, then whoever got there first).
- **First launch:** with no saved profile, **CHOOSE YOUR CALLSIGN** opens over the cockpit: type a name (Enter or
  CONFIRM) or take the generated **USE AGENT-nnnn**. Esc does not skip it. Until then you show as `UNKNOWN`;
  the OS user name is never used.
- **Saved per user** (in `~/.config/shardline`, `%APPDATA%\shardline` or `~/Library/Application Support/shardline`;
  `VETF_CONFIG_DIR` overrides): the name (`profile.ron`), the recent games (`recent.ron`, with the mode each was
  joined in), the loadout presets (`loadouts.ron`), the player ID (`identity.ron`), friends (`friends.ron`) and
  match history (`history.ron`).

### Loadout
Opens from the lobby's **LOADOUT** and the ESC menu's **LOADOUT**; presets **A / B / C**, **+ SAVE AS**, **CONFIRM**.
- **Team deathmatch and free-for-all** (user direction 2026-10-08, `deathmatch_loadout` in `rules.ron`): the gun,
  its attachments and its **MAGAZINE** type (everyone carries six of it), then **one ARMOR tier** (T1 1/1/1/1 Light,
  T2 2/2/2/2 Medium, T3 3/3/1/1 Medium, T4 4/4/3/2 Heavy, as head / torso / arms / legs), then **one AMMO type** for
  all six magazines, then the points used against the total. Points: total 8; armor 1 / 2 / 3 / 5; ammo once,
  Standard 0, AP and RIP I / II / III 1 / 2 / 4; magazine standard 0, extended 1, drum 2. T4 armor and a tier III
  round never fit together. Every card shows its points, red when picking it would go over. No agent pick (these
  modes have no abilities; everyone keeps the jetpack): the host deals everyone a random agent when the match
  starts, kept for the match. No halo pick: everyone wears the one halo (Mender). The host shapes whatever a client
  sends the same way and refuses what is over the points. In the lobby a confirmed loadout is worn at once; in a
  match it applies at the next spawn.
- **Applying:** CONFIRM, or Esc / BACK when the picks are within the points. Over the points the first Esc shows
  a notice and a second Esc discards the edits. Opened from the death screen there is no CONFIRM: valid edits go
  to the host as they are made, and **RESPAWN** (with its timer) takes CONFIRM's place; over the points it reads
  OVER THE POINTS and stays blocked until the picks are fixed.
- **Keys:** Q / E switch column, the arrows move, Enter picks; BACK and CONFIRM close the focus order. 1 / 2 / 3
  load a preset, R resets the slot (or the ammo / magazine row) under the focus.
- **Gun range:** the full screen: agent, halo core, a tier per arc and up to six magazines, each with its own ammo
  (no budget).
- Presets saved by older builds load as they were; team deathmatch and free-for-all open them as their nearest
  picks (an armor tier, slot 1's ammo in six magazines).

### Hosting and joining

**Internet play (default):** choose HOST GAME with WHO CAN JOIN set to **Join code**.
The host runs the match; Iroh connects friends directly where possible and uses public relays when
necessary. Nobody needs Tailscale, a Steam account, or manual port forwarding.

1. Host a match or the gun range. Allow up to 30 seconds for the internet invite to become ready.
2. Hold Tab or press Esc to see the invite status, then press **F6** to copy the invite.
3. Send that invite to friends. They paste it in JOIN GAME and select JOIN LOBBY.
4. Invites start with `SL1-` and are valid only while that hosting session is running.
   Restarting hosting creates a new identity/invite. Recent entries for old sessions will no longer connect.

System clipboard support is enabled, including Ctrl+V and the PASTE button.
The public Iroh discovery and relay services need internet access and are rate-limited, with no uptime
guarantee. A relayed connection can have higher latency. If the host leaves, the match ends.

**Friends (no invite links):** **F7** (or FRIENDS on the ship console, in the lobby and in the ESC menu) opens COMMS:
- **PROFILE:** your callsign and your **friend code** (`SLF-…`, the same every launch: the game makes a player ID
  once and keeps it in `identity.ron`). COPY it and send it to a friend once. **ONLINE** off stops the friends
  network entirely.
- **FRIENDS:** paste a friend's code in ADD FRIEND; they get a pop-up to ACCEPT or DECLINE (it waits in their
  FRIENDS if they were offline). Friends show online, in the menu, in a lobby (mode, map, players) or in a match.
  **JOIN** gets you into a friend's game; **INVITE** (from your game) pops up on theirs, and their JOIN brings them
  in. Players of this match (or the last one) can be added with ADD FRIEND; REMOVE and BLOCK are per friend.
- **HISTORY:** your last 200 finished matches (`history.ron`), with everyone you played with and ADD FRIEND.
- **WHO CAN JOIN = Friends only:** an internet game only your friends get into (from FRIENDS); there is no invite
  to share. Join code, LAN only and Direct IP work as before (and are the fallback).
- Only friends see what you are doing; your name and ID go only to players you add or play with. Two game
  instances on one machine share one player ID unless one is started with its own `VETF_CONFIG_DIR`.
  `VETF_FRIENDS=0` (and scripted runs) keep the friends network off.

**Direct IP / LAN:** select Direct IP or LAN only when hosting to avoid starting Iroh.
Friends can still enter `ip:port` or the old short address code. The default is UDP 47820.
Internet direct-IP connections still require a publicly reachable port or a VPN.
The LAN discovery list is not implemented, and LAN only is not a firewall/access-control boundary.

**Transport:** Iroh runs on a separate worker and carries unreliable QUIC datagrams. Loopback sockets
adapt these to Lightyear's existing netcode transport, one socket per remote peer. Bounded fragmentation
preserves packet boundaries without adding reliable-stream head-of-line blocking. Leaving stops the
worker and releases its sockets. Gameplay authority, prediction and replication remain in Lightyear.
This adapter can also carry a future headless server's packets; headless hosting and persistent
extraction inventories are not implemented by this change.

Optional environment variables (set before launching):
- `VETF_IROH_RELAY_ONLY=1`: disable direct IP transport to test relay fallback.
- `VETF_IROH_RELAY_URL=https://relay.example.com`: use your own Iroh-compatible relay.
  Endpoint-ID discovery still uses the public Iroh discovery service.

Validation:
```sh
cargo test --workspace
# Opt-in public-infrastructure smoke test; normal tests do not need public relays:
cargo test -p val_etf public_invite_roundtrip_and_shutdown -- --ignored --nocapture
# Run the same test with VETF_IROH_RELAY_ONLY=1 to check the relay path.
```

A real friend on a different network should still confirm gameplay and latency before a release.

### Controls

Every key below is the default and can be rebound in SETTINGS > KEYBINDS; look speed, FOV, the crosshair, HUD
and video options are in SETTINGS too (changes apply at once and are saved to `settings.ron` in the config
folder).

| Key | Action |
|---|---|
| WASD, mouse | Move, look. Moving forward sprints (AUTO-SPRINT, on by default in SETTINGS > GAMEPLAY) |
| Shift (hold) | Walk (silent). Scoped with the Warden, it also holds your breath |
| Alt (hold) | Sprint, when AUTO-SPRINT is off |
| Space | Jump. Press again in the air for the jetpack (hold); hold while moving into a ledge to mantle |
| Ctrl / C | Crouch. While running or sprinting forward: slide |
| F | Grab zipline |
| LMB | Fire. Works on the run: the gun comes up from the sprint and you keep your speed |
| RMB | Aim (ADS). Never slows you, and aimed shots are accurate in every movement state (sprint, slide, air, jetpack, zipline) |
| H | Fire mode |
| R | Tap: reload the next magazine in slot order. Hold: magazine radial; release over a slot (or press 1-6) to load it. Magazines keep their slots |
| B | Heal ring: click an item; a region item opens a second ring to pick the region. Right click steps back |
| T | Mag check. Gives an estimate only; there is no ammo counter anywhere (genre rule) |
| 4 / 5 | Throw a smoke grenade / a molotov (each life carries some, shown bottom right): where you look is where it goes, LMB held longer throws harder (a tap is a soft lob), RMB tosses it underhand. Smoke hides what is behind it and puts out fire; a shot through it leaves a short see-through tunnel |
| 6 | Throw a hand grenade, when you have one: a 5-kill streak gives one. It goes off 2.2 s after the throw with a 40 mm grenade's blast |
| G | With the UGL-40 under the Mako: fire a 40 mm grenade (three a life, a moment to load each; shown bottom right as READY / LOADING / EMPTY). It arms after 1.5 m and goes off on impact; its blast knocks everyone back, you too: jump, look down and fire for a grenade jump |
| Tab (hold) | Scoreboard: kills, deaths and ping per player |
| F6 | Copy the host's invite to the system clipboard |
| F7 | COMMS: friends, match history and your profile (anywhere; F7 or Esc closes it) |
| Esc | Match menu: resume, loadout, settings, key reference, leave (or stop hosting) |
| Space / Enter (dead) | Death screen: RESPAWN once the timer is out. L opens LOADOUT; Esc the match menu |

### Command line (automation and testing)
`val_etf [--host showhome|showhome_v3|wervik|range [--live] [--mode tdm|ffa]] [--join CODE|IP[:PORT]] [--name NAME] [--port PORT] [--width W --height H]
[--screenshot PATH --screenshot-after S] [--exit-after S] [--bot] [--yaw DEG] [--bots N]
[--weapon ID] [--ammo AMMO | --mags std,ap2,..] [--armor PRESET] [--attach A,B]
[--demo-ui reload|heal|heal-region|hud|menu-join|menu-join-ip|menu-host]`

- `--name` overrides the name saved from the ship console, for this run only (not saved; no first-launch prompt).
  `--host`, `--join`, `--bot`, `--screenshot` and `--demo-ui` runs never show the prompt either.
- `--demo-ui first-run|first-run-invalid|first-run-valid` opens the first-launch callsign prompt (empty, too
  short, valid) for screenshots.
- `--host showhome` opens the lobby, like CREATE LOBBY; add `--live` to start the match at once. `--mode ffa`
  hosts a free-for-all instead of team deathmatch (and preselects HOST GAME's MODE).
  `--demo-ui lobby-ready|lobby-switch|lobby-start` presses READY, SWITCH TEAM then READY, or READY then START MATCH
  a few seconds in, to test the lobby over the network; `lobby-ffa` (host) switches the lobby to free-for-all,
  readies and starts it.
- `--host showhome_v3 --live` starts the current four-home TDM preview. Use the same staged kit on host and
  joiners; asset-hash enforcement is pending. Reference placements are read fresh each session and user RONs
  remain untouched. The construction campus is excluded from this preview.
- `--host wervik` opens WERVIK (TEST), a made-up street block from the Wervik town kit (TDM or `--mode ffa`;
  `game/assets/maps/wervik/`, staged by `assets/maps/wervik/deploy.py`; `wervik_test` works too). Its card in the
  map registry is `assets/data/maps_wervik.ron`.
- `--demo-ui settings-gameplay|settings-mouse|settings-keybinds|settings-video|settings-audio|settings-hud` opens
  that Settings tab from the main menu. `--demo-ui esc|esc-stop|esc-restart` opens the ESC menu or one of its
  confirms over a hosted match. `ads` holds aim down sights (`sprint` / `sprint-ads` hold sprint, and aim, for a
  `--bot`), `inspect` / `inspect-left` hold the gun across the view with its right / left side to the camera (to
  check attachments), `hud-fx` shows the damage flash and `overlay` keeps the performance overlay in a scripted run.
- `--demo-ui hit-fx` keeps hit markers (each kind in turn) and shield flashes going on the nearest other player,
  for screenshots of the hit feedback (with a `--bot` joining, or as the joiner).
- `--port` sets HOST GAME's port (and so `--host`'s).
- `VETF_ASSETS` points the game at another asset folder. Without it the game finds `game/assets` from wherever the
  exe was built (`target/debug`, `target/release`, `target/<triple>/release`) or an `assets` folder next to a
  copied exe.
- `--bot` drives the local player.
- `--bots N` (when hosting) adds N test bots once the game is up, like pressing ADD BOT N times in the lobby: for
  solo testing. A bot is a player the host runs itself (no client): it takes a seat (in team deathmatch on the
  team with fewer players), plays the default loadout, stands where it spawns and shoots at your head when it
  sees you. Its numbers are in `assets/data/bots.ron`.
- `--yaw` makes the bot hold a heading and shoot, which is useful for testing hits over the network.
- `--mags` lists magazines in slot order (up to six); `--ammo` loads every default magazine with one ammo.
- `--demo-ui reload|heal|heal-region` opens a ring menu for screenshots (the heal ones also hurt the host's player).
- `--demo-ui menu-join|menu-join-ip|menu-host` opens the ship console's PLAY with JOIN (code or direct IP tab) or HOST
  GAME flyout with its field focused, for screenshots. `--demo-ui loadout|loadout-ammo|loadout-attach` opens the
  Loadout screen (over the lobby or match with `--host` / `--join`). `--demo-ui loadout-set:TIER,AMMO[,MAG][,GUN]`
  (e.g. `loadout-set:3,ap3,mag_45`) also clicks that gun, magazine type, armor tier and ammo on the deathmatch
  layout; `loadout-pick:...` then confirms, readies in the lobby and (the host) starts the match: a host and a
  `--bot` joiner both pick and play.
- `--demo-ui impacts|impacts-sheet[:x,y,z]|impacts-live|impacts-idle` (in a match, best with `--camera`): bullet
  marks for screenshots. `impacts` fires once through a 9x5 grid over the view (the real shot path), `impacts-sheet`
  lays every surface kind (rows) in every variant (columns) on the face under the view centre (or toward x,y,z),
  `impacts-live` fires 12 shots a second at random points over the view (debris included) and `impacts-idle` fires
  none; those two log the marks, the debris and the frame rate every 2 s.
- **Screenshot and demo runs** (`--screenshot` or `--demo-ui`) ignore the desktop's display scale: the window
  renders at scale factor 1, so `--width 1920 --height 1080` gives exactly a 1920x1080 image, also on a HiDPI
  screen (a normal run follows Windows scaling, so 1600x900 at 200 % is a 3200x1800 window). They never grab or
  hide the mouse cursor, and the mouse does not turn the view or fire in the match, so a test run cannot
  capture your mouse. `--bot` runs do not grab the cursor either. Always pass `--exit-after` in automated runs.

For example, a local two-process test:

```sh
val_etf --host range --name HOST &
val_etf --join 127.0.0.1:47820 --name JOINER --bot --yaw 90
```

## Layout

| Crate | What |
|---|---|
| `crates/vetf_sim` | Engine-free gameplay: data loading, damage/halo/health pipeline, weapons (fire rate, reloads, mag checks, spread, bloom, recoil), the character controller and brush collision, hitboxes and lag compensation, and the Showhome and Range levels. No Bevy, so it is fast to test and runs identically on host and clients. |
| `crates/vetf_net` | The lightyear protocol: replicated components, `PlayerInput`, messages (`Hello`, `ShotClaim`, `HitConfirm`, `DamageTaken`, `KillFeed`, `ShotFx`), channels, and join codes. |
| `crates/val_etf` | The game binary: menu, hosting and joining, the host authority (`server.rs`), the local player (`client.rs`), the shared predicted simulation (`shared.rs`), blockout rendering and the HUD. |
| `assets/fonts` | Barlow and Barlow Condensed (SIL OFL, see `OFL.txt`), the mockups' fonts, compiled into the binary. |
| `assets/models/weapons` | The Mako and Warden, their stocks and magazines, and the optics and tactical attachments: copies of the Blender exports in the repository's `assets/weapons/` (Git LFS). `assets/data/weapon_models.ron` maps each gun and attachment id to its file and socket, and holds the first-person hip poses (`weapon_models.rs`). The Skink (hidden for now) has no model yet and keeps placeholder boxes. |
| `assets/characters/rain` | The player model everyone else sees: Blender Studio's Rain (CC BY 4.0, `CREDITS.txt`) with Quaternius's Universal Animation Library clips (CC0) retargeted onto her, one GLB with two LODs and 16 clips (Git LFS), built by the repository's `assets/characters/rain/` scripts, and `rain_arms.glb`, her arms for our own first-person hands (`render/fp_arms.rs`). `assets/data/player_anim.ron` holds how she moves, holds each gun and swings her hair (`render/rain.rs`, `rain_ik.rs`, `rain_springs.rs`); without the file players are capsules. |
| `assets/data/*.ron` | **Every gameplay number.** They are loaded at start-up, so you can tune without rebuilding; the build also has a copy compiled in. `cargo test` fails if they drift from `design/systems/data/*.json`, except for the deliberate changes in [DESIGN_DELTAS.md](DESIGN_DELTAS.md). |

### Netcode model
The design is a listen server. Its tick rate is a host setting (HOST GAME: 60 or 120 Hz, 120 by default); a client
joins at its host's rate (its netcode id says its rate, the host answers with `TickRate`, and a client at the other
rate reconnects at the host's). Every duration in `assets/data` is in seconds, so the game plays the same at both.

- **Inputs:** clients send inputs every frame, each packet repeating the last 1/6 s of ticks (10 at 60 Hz, 20 at
  120 Hz).
- **Prediction:** each client predicts its own movement and weapon, rolls back on mismatch (up to 1/3 s), and
  interpolates other players two snapshot intervals behind, plus a jitter margin (about 33 ms + margin at 60
  snapshots a second).
- **Shots:**
  - The shooter's client raycasts against what it sees and sends a `ShotClaim`: shot number, ray, the tick it was
    viewing, zone and point.
  - The host has simulated the same shot from the same inputs. Ammo, fire rate and spread seed are
    host-authoritative.
  - The host checks the claim: muzzle position, aim cone, rewinding the victim by at most 200 ms, an inflated
    zone hitbox, and line of sight through the level. Then it applies halo and zone damage.
- **Replication:** the host sends 30, 60 or 120 snapshots a second (HOST GAME or the lobby; 60 by default, 120
  only at 120 Hz). The lobby shows the host's upload for it.

## Status: what works, what's next

**Works (tested):**
- Host and join over UDP, verified with two processes.
- Prediction and interpolation.
- Shot claims with lag compensation; hits, kills, kill feed and respawn.
- Death screen: a death cam that turns to your killer (no replay), the killer's gun, distance and a rough read
  of their health (their halo only from a scan of them still showing), the life's damage taken and dealt per player
  and zone, LOADOUT and RESPAWN.
- TDM score, timer and match end; free-for-all (`--mode ffa`) kills, timer and match end.
- Per-arc halo shields and per-zone HP with spill. No halo shows over players (DIRECTION_LOG 42): the SCAN (hold
  the crosshair on an enemy about a second; a cooldown; the target is warned) shows their shield per part and weight
  class, and a hit flashes the shield on the part hit. No player's shield is on the wire: the host sends a scan's
  readout to the scanner alone and each player their own shield (DESIGN_DELTAS 97).
- Two guns: AR-7 Mako and VK-50 Warden. The SK-9 Skink SMG (the only gun that loads RIP) is out for now: it stays
  in `weapons.ron` with `hidden: true` (see DESIGN_DELTAS 30).
- Ammo class × type × tier: one type for every magazine in team deathmatch and free-for-all, picked per magazine
  (up to six ordered magazines) in the gun range.
- Rulesets: team deathmatch has no bleeding or broken-limb penalties; the range runs the full rules.
- Healing items with a heal ring: whole-body items (the only kind in team deathmatch) and region items.
- Smoke grenades and molotovs (DESIGN_DELTAS 32): a deterministic, host-run throw with bounces; smoke clouds
  that hide players from bots and markers and put out fire; burning areas that hurt through halo and health.
- 40 mm grenades from the UGL-40 (DESIGN_DELTAS 44): an arming distance, impact detonation, splash with falloff
  that walls block, self-damage and knockback (grenade jumps, predicted for the shooter).
- Deathmatch variants the host picks in the lobby: SKYSHOT (DESIGN_DELTAS 43) and LAUNCHERS (DESIGN_DELTAS 45:
  everyone with the GL-6 grenade launcher, no jetpack, 18 % faster; bots lob at you).
- The full movement set: sprint, slide, jump, jetpack with design max-rise values, mantle, zipline, step-up and
  ramps.
- Recoil pattern and recovery; ADS behaviour.
- Mag check estimates.
- Both maps as blockouts.

**Not done yet:**
- UPnP and the LAN beacon (JOIN GAME's ON YOUR NETWORK tab, HOST GAME's LAN ONLY).
- Lobby passwords, and lobby names and player counts for other players (RECENT shows `—` for ping and players).
- Range targets and aim-lab modes. `maps::range_targets()` exists, but nothing spawns from it yet.
- Character abilities (Kestrel scan, Solace heal) and energy drain.
- Warden sway and hold-breath, the bipod, aim punch, and Bulwark flinch reduction.
- Real art: glTF characters, weapons and halos. Everything is blockout boxes for now.
- Security: netcode uses a fixed private key, so this is a prototype for friends only.

**Known limits:**
- Leg spraying is only faster than shooting the torso with RIP in the SMG, against bare legs (by design).
- Some "not standable" roofs are flat in the blockout.
- On a CPU software renderer running two copies of the game (this cloud container), the frame rate gets so low
  that lightyear can drop inputs (more than 64 ticks out). It is fine on real GPUs.
