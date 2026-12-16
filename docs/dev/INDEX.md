# The indexes and the catalog

```
node tools/dev.mjs index                       # about half a second; writes game/index/ (ignored by git)
node tools/dev.mjs index --thumb-job f.ron     # also a capture job of kit sheets for pieces without a picture
```

| File | Holds |
|---|---|
| `index.json` | counts and the list of files |
| `maps.json` | every map: id, kind (code / data), base map, layer files, prefabs folder, shots, view/check commands |
| `sectors.json` | every sector file: map, name, about, bounds, counts per list, prefab instances |
| `kit.json` | every kit piece: id, name, group, size (default/min/max m), collision, materials per part, settings, triangles, thumbnail, a line to paste |
| `props.json` | the glTF props (`props/catalog.json`): category, tags, size, collision, LOD, thumbnail |
| `prefabs.json` | every prefab: id, category, tags, size, file, nested prefabs, contents, child ids, a line to paste |
| `materials.json` | material ids: `phys` (bullets), decals, material and lighting files |
| `cameras.json` | each map's capture shots and viewer bookmarks |
| `commands.json` | the dev commands |
| `catalog.html` | all of it as a searchable page with pictures (open it in a browser) |

Kit pictures are read from `art/mocks/kit/thumbs/<id>.png`: run the `--thumb-job` file with
`node tools/capture_job.mjs <file>` (kit sheets, `design/systems/MAP_KIT.md` 5.2) and copy the pictures there.
Prop pictures come from `game/assets/props/_thumbs/` (`tools/render_prop_thumbs.py`).
