# The map viewer

`val_etf --view <map>` opens one map in the game's own renderer (cel shading, ink, lighting, the same geometry and
collision), without the menu, the network, players or bots. It starts in a few seconds (dev_yard: the window and the
level in under a second after start-up). The viewer never hosts or joins a game.

```
node tools/dev.mjs view <map> [--camera <name>] [--sector <file stem>] [--only-sector] [--size WxH]
                              [--lighting vibrant|original|bright]
node tools/dev.mjs view <map> --capture-all          # a picture from every camera, bookmark and sector, then exit
node tools/dev.mjs view <map> --shot <name> --exit   # one picture from --camera/--sector, then exit
```

Scripted runs (`--capture-all`, `--shot`) render in a hidden window and write to
`art/mocks/capture/<map>/viewer/` (`camera_<name>.png`, `sector_<stem>.png`). For the map's standard capture set use
`node tools/dev.mjs capture <map>` (`design/systems/CAPTURE_MODE.md`).

## Keys (F1 shows them)

| Key | Does |
|---|---|
| WASD, Space / Ctrl, Shift | move, up / down, fast |
| hold right mouse, wheel | look, speed |
| V | walk on the level's collision (the player's capsule and step) or fly |
| 1-9, Tab / Shift+Tab | jump to the map's named cameras, bookmarks, sectors, spawns, extracts, markers |
| left click | inspect: id, kind, sector file, position, yaw, size of what is under the cursor |
| Ctrl+C | copy the selection (or the camera as a capture shot) as RON |
| Ctrl+B | save a bookmark in `assets/maps/<map>/viewer_cameras.ron` |
| F2 / F3 / F4 | collision boxes / markers, spawns, extracts, lights, zones / wireframe |
| F10, K | the bots' walk grid; line of sight from the camera to every spawn and marker |
| F11 | stats: FPS, entities, meshes, visible, triangles, lights, materials |
| L; `,` `.`; `-` `=` | lighting style; turn the sun; raise / lower it |
| F12; Shift+F12; Ctrl+F12 | screenshot; mark "before"; "after" + `compare.png` (the after picture with changes in red) |
| F5 | reload the map's files by hand (automatic in a dev build) |

## Live editing

Keep the viewer open and edit the map's files (`MAP_DATA.md`): sector files, prefabs and the kit re-apply in about a
second where the camera is; `lighting.ron` changes on the next frame; `map.ron` rebuilds the level. A broken file
keeps the last good state and logs which file and why. Live reload needs the `dev-reload` feature, which
`node tools/dev.mjs build` turns on.
