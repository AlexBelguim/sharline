# Capture mode and live reload (for agents)

Approved by the user on 2026-12-08: agents may launch the game **in capture mode, for pictures only**. No playing, no
live checks, no fps measurement. Capture mode renders real pictures of a map with the game's own renderer (the cel
shader, `lighting.ron`, `interiors.ron`, shadows, fog, water, the map's moving parts and states), so you can check
your art and send pictures to the user before they playtest. The three.js previews of `design/maps/BUILD_BRIEF.md`
miss all of that.

Code: `game/crates/val_etf/src/capture.rs` and `capture/`, `game/crates/val_etf/src/dev_reload.rs` and `dev_reload/`;
the map states' registry is `game/crates/vetf_art/src/capture/states.rs` (re-exported as `val_etf`'s `capture::states`,
so a map's art crate registers its states without the game).
Data: `game/assets/data/capture/settings.ron` (how pictures are taken) and `game/assets/data/capture/<map>.ron` (a
map's standard shots).

## What a capture run does (and does not do)

- No window ever appears and nothing takes the focus: the game's window is created hidden and never shown, and the
  view renders into an offscreen image. (Checked on 2026-12-08 by polling the process's windows through a run: the
  game window was never visible and the process never had the foreground. The one window Windows counts as
  "visible" is winit's 13x13 message helper, which is layered, transparent, no-activate and a tool window: nothing
  is drawn, no taskbar entry.) No sound (the master volume is 0). No HUD, menus or prompts in the pictures (every
  UI root is hidden; no ammo counter can show). The mouse is never grabbed (the match stays paused).
- It reads and writes none of the player's files: its config folder is a scratch one (`%TEMP%\vetf_capture\config`),
  so the user's settings, profile and friends are untouched. No friends service, no game port, no server, no
  players, no bots: the level is loaded straight into the match state the way hosting loads it.
- Settings are a new player's (`assets/data/settings.ron` defaults) unless the job sets `lighting`, `quality` or
  `shadows`.
- Before each picture it waits until the frame is steady: the level has been in for `min_load_s`, the camera has
  been on the shot for `settle_frames` and `settle_s`, and then for `quiet_frames` frames in a row no asset finished
  loading, no render pipeline (shader) was waiting to compile and the entity count held. So no half-loaded frame and
  no shader-compile frame. A shot that never gets steady fails after `shot_timeout_s` (the sidecar says why).
- Exit codes: **0** every picture written; **2** the job is wrong (unknown map, state, shot name or value; nothing
  rendered, the message says what is wrong); **3** a picture failed (see the sidecar); **4** the sidecar could not be
  written.

## Running a capture

**Which exe is current.** The paths below use `C:/vetf-target/cap` as the example target folder. The shared capture server the kit agent keeps running is built into `C:/vetf-target/kit` from the worktree `C:/vetf-target/kit-wt` (`C:/vetf-target/kit/debug/val_etf.exe`), and `C:/vetf-target/cap/debug/val_etf.exe` may be stale: run one-off captures (a fly-through, `--capture-map`) with the exe from the folder you last built into, from your own checkout, not from the server's worktree. Jobs for the running server still go to `C:/vetf-target/cap/jobs` and pictures to `C:/vetf-target/cap/out`. **Where relative out folders start** (a job's `out`, a fly-through's frames and video): `VETF_REPO` if set; else the checkout the exe was started in (the current directory or a folder above it that holds `game/assets/data/rules.ron`); else the tree its assets are read from. So an exe built from another worktree writes into your tree when you start it from your checkout's `game/` folder. The shared server is started in the kit worktree, so it sets `VETF_REPO` to the main tree.

Build once (your own target folder, heavy CPU through the host agent). The `dev-reload` feature is only needed for
live reload; plain capture works in any build:

```
CARGO_TARGET_DIR=C:/vetf-target/cap node tools/build_queue.mjs --label "capture build" -- \
  node F:/git/host-agent/tools/with-slot.mjs --cpu --label "capture build" -- \
  cargo build -p val_etf --features dev-reload
```

Every cargo build, test or check goes through the build queue (`tools/build_queue.mjs`, run from the repository
root): at most two run on this PC at once, because more fill the RAM and page to disk. "[build_queue] ... waits its
turn" is normal, not a hang: don't stop or retry it. Run one cargo command at a time. Capture runs themselves don't
go through the queue.

Run it through the GPU slot. A map's standard shots:

```
node F:/git/host-agent/tools/with-slot.mjs --gpu-light --label "capture harbour_yard" -- \
  C:/vetf-target/cap/debug/val_etf.exe --capture-map harbour_yard
```

Flags for `--capture-map <map>`: `--shots a,b` (some standard shots; default all), `--tick N`, `--state key=value`
(repeat it), `--lighting vibrant|original|bright`, `--quality low|medium|high|ultra`, `--shadows low|medium|high`,
`--fog off|3` (every shot's fog: off, or its distances times 3), `--size 1600x900`, `--out DIR`, `--flythrough`,
`--flythrough-samples N`, `--flythrough-at 0,12.5` (the map's fly-through: below).

Or a job file (anything a job can say):

```
C:/vetf-target/cap/debug/val_etf.exe --capture path/to/job.ron
```

```ron
// A capture job. Positions: design frame (x east, y north, z up, metres; the frame of design/maps/ and of the
// map's layout code). Bevy is (x, z, -y); you never need it here.
(
    map: "harbour_yard",
    out: "art/mocks/capture/harbour_yard",   // relative to the repository root; default art/mocks/capture/<map>
    size: (1600, 900),                       // default: capture/settings.ron
    tick: 600,                               // the sim tick the moving parts are shown at (net.ron's rate)
    lighting: "vibrant",                     // LIGHTING STYLE: vibrant | original | bright (default: a new player's)
    quality: "high",                         // low | medium | high | ultra (default: a new player's settings)
    shadows: "high",                         // low | medium | high, over the preset
    states: { "road_trucks": "off" },        // the map's registered states (below)
    fog: Scale(2.0),                         // every shot's fog over the map's: Off, or Scale(m) (distances times m)
    standard: ["quay_edge", "bird"],         // standard shots: ["all"], some names or []; default: all of them
                                             // when `shots` is empty, else none
    shots: [
        // an eye and a point to look at
        (name: "quay_low", eye: (25.5, 59.6, 1.7), look_at: (12.0, 61.9, 0.2), fov: 70,
         note: "what this picture is for (goes into the sidecar)"),
        // an eye and a compass bearing (0 north, 90 east) and a pitch (up from level; negative looks down)
        (name: "gate_north", eye: (6.0, 40.0, 1.7), yaw_deg: 0, pitch_deg: -5),
        // the whole map from above: looking along yaw_deg, pitch_deg down, framed with margin to spare (no fog
        // unless the shot or the job gives one)
        (name: "high", bird: (yaw_deg: 200, pitch_deg: 60, margin: 1.1)),
        // a bird view with the map's fog pushed out four times as far, for a bit of air
        (name: "high_air", bird: (yaw_deg: 200, pitch_deg: 60), fog: Scale(4)),
        // straight down, no perspective, no fog: the whole map (ortho: 0) or a width in metres round look_at
        (name: "top", ortho: 0),
        (name: "top_docks", ortho: 120, look_at: (40.0, 50.0, 0.0), yaw_deg: 90),   // east at the top
        // a shot can set its own tick and states (over the job's)
        (name: "crane_later", eye: (33.0, 17.0, 6.0), look_at: (52.5, 34.0, 3.0), tick: 1800,
         states: { "road_trucks": "on" }),
    ],
)
```

Shot rules: `name` is the file name (`<name>.png`; lowercase letters, digits, `_`, `-`). A shot has either `eye` with
`look_at`, or `eye` with `yaw_deg` (and maybe `pitch_deg`), or `bird`. `fov` is the horizontal field of view in
degrees (default 80; 50 for a bird view). A bird view looks at the middle of a box and backs off until all eight
corners are in the picture (`margin` 1.0: touching the edge). The box is the map's drawn collision (clip brushes
left out), which takes in far-off set dressing (Harbour Yard's ship and outer warehouses); give
`bounds: ((x0, y0, z0), (x1, y1, z1))` (design frame) for the playable area. A map without a shots file gets one
standard shot, `bird`.

**Overviews of big maps: `ortho` and `fog`.** From high up or far away the map's distance fog swallows everything
and the picture comes out as one flat fog colour. Two remedies, both data in the shot (or the job):

- `ortho: <width_m>` instead of `eye` or `bird`: straight down with no perspective and no fog, the picture
  `width_m` metres wide, centred on `look_at` (x, y) or the map's middle, with the bearing `yaw_deg` at the top
  (default 0: north up, east right). `ortho: 0` fits the whole map (its drawn collision, with the bird `margin`).
  An ortho shot takes no `eye`, `bird`, `pitch_deg` or `fov`. This is the layout picture for any map, however big.
- `fog: Off` or `fog: Scale(m)` on a shot (or on the job, or `--fog off|m` on the command line, for every shot
  that has none): no distance fog, or the map's fog with its distances times `m` (`Scale(4)`: it starts four times
  as far away; the colour stays). Precedence: the shot's `fog`; an ortho shot has none; then the job's; then a bird
  view's default, `bird.fog` in `capture/settings.ron`, which is `Off`. Other shots keep the map's own fog.

The override touches only the picture: it is put on the camera after the game's fog systems (the lighting, the
interiors' fog blend) and taken off before the next frame, so they go on from the map's fog. No fog makes a bird
view's sky and far set dressing crisper than in play; use `Scale(m)` for a picture that keeps some air.

**The builder's proposal view: `builder`.** `builder: (proposal: true)` in a job loads the map with the pending
changes of `game/assets/maps/<map>/placements.proposal.ron` applied and shows them as the in-game ghosts (added
green, changed yellow, removed red); `panel: true` also draws the PROPOSALS panel (top right) over the picture.
`base: "<path>"` (relative to the repo root, or absolute) stands in for the user's `placements.ron` as the layer the
proposal is compared with, without touching that file. See `design/systems/BUILDER_MODE.md`.

**A picture of one proposed change: `focus`.** In a `builder: (proposal: true)` job, a shot with
`focus: (id: "<item id>")` (no `eye`, `bird`, `ortho`, `look_at`, `yaw_deg` or `pitch_deg`) places its own camera:
the change's box fills about a third of the picture's height (`fill: 0.2` in the focus, or `builder.ron`
`frame.fill`), and the camera tries pitches, distances and compass headings (`builder.ron` `frame`) until rays from
it reach nearly all of the box past everything that stops a bullet (walls, roofs, containers). The change gets a
bright outline in that shot. Without `id` it frames the first pending change; an id with no pending change logs a
warning and takes a bird's-eye view instead.

## Fly-throughs (DIRECTION_LOG 60)

A fly-through is a camera path rendered frame by frame and encoded to an MP4 that plays on a phone. Every map's
capture file can hold its show-off path, `flythrough: (..)` next to `shots`:

```ron
(
    shots: [ /* .. */ ],
    flythrough: (
        seconds: 60,               // the whole path; or give every key an `at` (s) instead
        tick: 27000,               // the sim tick at the first frame; it runs on with the video (+ t x net.ron's rate)
        states: { "vent": "quiet" },   // the map's states, as for shots (the tick still runs the movers that follow it)
        fog: Scale(2.5),           // over the map's fog for the whole video (Off, Scale(m)); default the map's
        fov: 70,                   // every key's field of view unless it gives its own
        note: "what the path shows",
        keys: [
            (eye: (700, 300, 160), look_at: (600, 600, 40), note: "high over the south, the gorge ahead"),
            (eye: (620, 520, 30), look_at: (600, 700, 20), fov: 60),
            (eye: (560, 700, 70), look_at: (560, 760, 60)),
            // a key with the same eye and another look_at turns the camera on the spot (it takes time too)
        ],
    ),
)
```

The camera flies a centripetal Catmull-Rom spline through the keys' eyes, spaced by arc length so its speed is even,
with a smooth speed-up over the first `ease_s` seconds and a slow-down over the last (`settings.ron` `flythrough.ease_s`,
or `ease_s` in the fly-through). The point looked at and the field of view follow their own splines and reach each key
together with the eye; a turn on the spot counts `look_weight` of the target's travel, so it takes time instead of
snapping round. With an `at` on every key (the first 0) the camera is at each key at that second, the speed changing
smoothly between them and at rest at both ends. Positions are design frame, as for shots.

Rendering:

```
# check the framing first: N stills spread along the path (or --flythrough-at 0,12.5,30), into <frames>/stills
node F:/git/host-agent/tools/with-slot.mjs --gpu-light --label "flythrough hullfall" -- \
  C:/vetf-target/cap/debug/val_etf.exe --capture-map hullfall --flythrough-samples 5
# the frames: C:/vetf-target/cap/frames/<map>/flythrough_00000.png .. and flythrough.json (for the encoder)
node F:/git/host-agent/tools/with-slot.mjs --gpu-light --label "flythrough hullfall" -- \
  C:/vetf-target/cap/debug/val_etf.exe --capture-map hullfall --flythrough
# the MP4: art/mocks/maps/<map>/flythrough.mp4 (Git LFS); the frames are deleted after a good encode
node F:/git/host-agent/tools/with-slot.mjs --gpu-light --label "flythrough encode" -- \
  node tools/flythrough_encode.mjs hullfall
```

- The first frame waits for a steady frame like a shot (the settle and quiet rules). After that each step holds its pose
  `hold_frames` frames and needs `quiet_frames` frames in a row with no asset loading and no pipeline compiling before
  its picture is taken, so no frame is written while a shader compiles; a step that never gets there fails the video
  after `frame_timeout_s`. The game's clock runs on the video's time (1/fps a frame, whatever the render speed), so
  water, effects and every mover that follows the clock or the tick move at their real speed in the video.
- Before rendering, the path is checked against the map's collision: the sidecar (and the log) lists every stretch
  where the eye is inside geometry, passes through a wall or the ground between two frames, or comes nearer than
  `clearance_m` to it. Map edges and the sky dome are not checked: look at the stills.
- A job can carry one too: `flythrough: ()` is the map's, and fields set in it go over the map's (`keys` replace
  them); the job's `size`, `fog`, `lighting`, a `tick` other than 0 and its `states` go over the fly-through's.
  `samples: N` or `stills: [s, ..]` in it render stills instead of the video. A fly-through job with no shots keeps
  its sidecar with its frames. Frames: 1920x1080 at 30 fps unless set (`settings.ron` `flythrough`).
- The encoder (`tools/flythrough_encode.mjs`, numbers from `settings.ron` `flythrough.encode`, written into the
  manifest): H.264 with `h264_nvenc` (falling back to two-pass `libx264`), yuv420p, BT.709, `+faststart`, a key frame
  every 2 s, at a bit rate aimed at `target_mb` (30 MB); a video outside 15-40 MB is encoded once more at a corrected
  rate. `--keep` keeps the frames.

## What you get

In the out folder: `<shot>.png` for every shot, plus `capture.json` and `capture.md` listing the map, the tick and
states of each shot, where its eye was and what it looked at (design frame), the field of view (or the ortho
width), the fog override, how long it waited, and any error or warning. A picture that is 97% or more one flat
colour is flagged (fog swallowed the view, or nothing drew). **Look at the pictures yourself** (open the PNGs)
before you send them on.

## Standard shots for your map

Add `game/assets/data/capture/<map_id>.ron`:

```ron
(
    shots: [
        (name: "spawn_a", eye: (6.0, 35.0, 1.7), look_at: (40.0, 35.0, 1.5), note: "team A's view out of spawn"),
        (name: "bird", bird: (yaw_deg: 20, pitch_deg: 50)),
        (name: "top", ortho: 0, note: "the layout from straight above"),
    ],
)
```

Harbour Yard's (`capture/harbour_yard.ron`) is the example: the crane rail, the quay edge by a bollard, the fence by
the road (the three shadow-flicker spots of DIRECTION_LOG 54), the yard crane where trucks drive in under it, the
warehouse inside, a bird view and a `top` ortho view. Then "all standard shots of rimewell in state X" is
`--capture-map rimewell --state whiteout=on`.

## Your map's own states

The tick is handled for every map: capture holds the simulation clock (lightyear's `LocalTimeline`) at the job's
tick, so moving parts that follow the tick (`vetf_sim::maps::scripted_at`) are where that tick has them. Parts that
follow the frame clock (`Time`) and anything else (weather, power, a vent's phase, a list angle) need a registration
in your map's art crate (`game/crates/maps/<map>/art/`), one call in your plugin's `build`:

```rust
use crate::capture::states::{CaptureStatesAppExt, MapState, MapStates, StateKey};

app.add_capture_states(MapStates {
    map: MAP_ID,
    keys: &[
        StateKey { key: "whiteout", values: &["off", "on"], about: "the storm's white-out" },
        StateKey { key: "vent_phase", values: &[], about: "seconds into the vent cycle (any number)" },
    ],
    apply: |world: &mut World, state: &MapState| {
        // state.get("whiteout"), state.tick, state.secs() (= tick / hz)
        // set a resource your systems read, move or hide entities, override what your Update systems did
    },
});
```

A job naming a state your map has not registered, or a value not in `values` (empty `values`: any value), is
refused before anything renders. `apply` runs every frame of the capture in `PostUpdate`, before transforms
propagate, so it runs after your `Update` systems and can override them; keep it cheap and write only what differs.
Harbour Yard's registration (`capture/harbour_yard.rs`) is the worked example: it puts the yard crane, the quay
cranes and the road trucks where the tick has them, and has a `road_trucks: on|off` state.

## Live reload (`dev-reload` feature)

Off by default; normal builds do not change. Build with `--features dev-reload` to get:

- **Shaders, textures, models**: Bevy's asset file watcher (`bevy/file_watcher`). Edit `game/assets/shaders/*.wgsl`
  and the materials using it recompile.
- **Data files**: a watcher scans `game/assets/data/**/*.ron` (every `reload.poll_s`, a change counts once the file
  holds still for `reload.debounce_s`) and sends `DataFileChanged(path)`; **F5** sends it for every opted-in file.
- Opted in now (`dev_reload/picture_data.rs`): `data/lighting.ron` (the lighting resource is replaced: shows at
  once), `data/interiors.ron`, `data/harbour_art.ron` (cel materials take the new numbers at once) and everything
  under `data/new_maps/`, plus the builder's layer files (`maps/<map>/placements.ron`, `placements.proposal.ron`,
  `placements.editor.ron`) and `data/builder.ron`. Files read when the level is spawned rebuild the level in a capture session; in a played
  match they show from the next match (gameplay data is never swapped mid-match).
- Not yet: `data/ui_theme.ron` is read once into a global (`ui_kit::theme`); it needs a reload hook there first.

Opting your own data in is one line in your plugin (paths relative to `game/assets`, a folder ends in `/`):

```rust
use crate::dev_reload::DataReloadAppExt;

app.reload_resource_on_change("data/new_maps/rimewell.ron", RimewellArt::load); // replace a resource
app.on_data_change("data/new_maps/rimewell.ron", |world| { /* update materials... */ });
app.respawn_level_on_change("data/new_maps/rimewell.ron");                      // rebuild the level (capture)
```

## The capture server (change a file, get a picture in seconds)

```
node F:/git/host-agent/tools/with-slot.mjs --gpu-light --label "capture server" -- \
  C:/vetf-target/cap/debug/val_etf.exe --capture-serve C:/Users/<you>/AppData/Local/Temp/vetf_capture_jobs
```

(Use your scratchpad or temp folder; run it in the background.) It stays open, invisible and silent, and takes jobs
dropped into the folder as `<name>.ron` files, oldest first:

- A taken job moves to `done/<name>.ron`; when its pictures are written, `done/<name>.result.json` appears (the same
  report as `capture.json`; poll for it). `status.json` says `idle` or `working` and on which job.
- Every job re-reads the opted-in data files and rebuilds the level first (`reload: false` in a job skips that, for a
  quick second angle on an unchanged level). So: edit a data file, drop the job again, get the new picture.
- With `rerun_on_change: true` in a job (and the `dev-reload` build), the server takes that job again by itself
  whenever a data file or a shader changes; `done/<name>.result.json` is rewritten with `run` counting up.
- **Only one server runs on the machine** (it holds a lock in `%TEMP%\vetf_capture\`; a second one exits with code
  2 and names the folder the first one serves).
- **Stop it** when you are done (it holds GPU memory and the GPU slot): put a file named `stop` in the folder. It
  also stops by itself after `serve.idle_exit_s` (30 min) without a job. Killing the process is safe too.

## Stand-ins: frames and machines in a picture (`cast`)

A job can put player frames and machines down in the level. They are drawn by the game's own code (the body and its
clips, the flat frame look, worn armor, the held gun; a machine's pieces, legs and sensor light), but nothing
simulates them: they stand where the job says.

```ron
cast: (
    frames: [
        // a frame id from frames.ron, its feet (design frame), the compass bearing it faces (0 north, 90 east)
        (frame: "android", at: (19.0, 58.5, 0.0), heading_deg: 157),
        // optional: pitch_deg (its aim), crouched, speed (m/s along its heading: the run clip), weapon (an id from
        // the weapons data; default the range's starting gun), armor (a tier 0 to 4 worn on every part)
        (frame: "standard", at: (21.0, 58.0, 0.0), heading_deg: 200, crouched: true, weapon: "smg", armor: 3),
    ],
    machines: [
        // kind: Hound | Skitter; look_deg turns the head; crouch 0..1; mind: idle | suspicious | engaged |
        // searching | stunned | destroyed (the sensor's colour and the head's tell); act: none | burst | melee
        // (the wind-up's tell); broken: a bit per broken part
        (kind: Hound, at: (16.4, 57.4, 0.0), heading_deg: 140, look_deg: 20, mind: "engaged", act: "burst"),
        (kind: Skitter, at: (21.0, 57.4, 0.0), heading_deg: 200),
    ],
),
```

`loot: (seed: 7, scan: (from: (166.2, 73.6, 14.4), t: 1.2))` lays the map's loot as a raid with that seed does, and holds a
loot scan (DIRECTION_LOG 89) from that eye, `t` seconds after the key.

`mission: Some("q3_dead_weight")` stands a campaign mission's own props (its pad, its tally board).

A job with an unknown frame, weapon, mind or act is refused before anything renders. `art/mocks/capture/frames_cast/
job.ron` is a worked example on Harbour Yard's quay.

## Limits

- Pictures only: nobody hosts a match, so no loot is in them and nothing moves by itself. Player frames and machines
  stand in a picture only when the job's `cast` puts them there (below). Doors stand as the level builds them.
- The game has no time of day; `lighting` picks the LIGHTING STYLE (`vibrant`, `original`, `bright`).
- Parts driven by the frame clock show at `tick / hz` seconds only if the map registers them (Harbour Yard does).
