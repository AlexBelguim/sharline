# Player frames, flat (DIRECTION_LOG 52)

The three robot frame bodies re-coloured to flat palette colours on the cel material, so they match the ink-and-cel
maps. The models are unchanged; only their colour texture is new. Rain (STANDARD's body, and every frame's fallback)
is a placeholder kept as she is (DIRECTION_LOG 20, 24): she keeps her baked textures and is not in these sheets.

- `frames_before_after.png`: all three, three-quarter front and back. The top two rows show the baked textures as the
  game drew them before. The bottom two rows show the flat palette with cel bands and the ink line.
- `<model>_turnaround.png`: one frame, before and after, from five angles plus two close-ups.
- `frames_with_armor.png` (when rendered with plates): the worn armor (DIRECTION_LOG 51) on the flat frames.

These are offline renders (three.js in headless Chrome, bind pose), not game screenshots. The banding and the ink
follow `cel.wgsl` and `ink.wgsl` closely but not exactly.

How they are made (from the repo root):

1. `python tools/frames_flat/make_flat.py` writes `game/assets/characters/<model>/<model>_flat.png` and
   `<model>_arms_flat.png` from the baked textures and `tools/frames_flat/palettes.json`. The palette per frame is
   at the top of that file.
2. `node tools/frames_flat/preview.mjs` renders these sheets. Run it through the host agent with `--gpu-light`.

The palettes:

| Frame | Colours |
| --- | --- |
| R6 (REARVIEW) | Olive shell with darker olive panels, cool grey mechanics, deep slate joints, cream stripes. The teal-ringed rear camera keeps its glow. |
| C3 (WORKFRAME) | Slate-blue shell and panels (one blue per surface: the baked brushing is gone), steel grey, deep slate joints, safety yellow with its hazard stripes. The twin lamps keep their glow. |
| SC2 (SCRAP CLAW) | Teal patina panels with rust-orange edges and claw arm, browns and khaki. Deep slate joints. |

None of them uses black. The darkest colour is a deep slate.
