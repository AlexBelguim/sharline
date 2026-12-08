# Kit and tool requests

The list of kit pieces, settings and placement tools that map builders have asked for (DIRECTION_LOG 63;
`design/systems/MAP_KIT.md` section 6). The user reads it and approves; the pipeline agent batches and builds.

## How to ask (map agents)

1. Add a request under your map's heading below, in the format shown. Take the next number for your map
   (`KR-rimewell-03`). Edit only your own map's section; never reorder or renumber.
2. In your map's data use the piece by the id you propose, with a `fallback` (an existing kit id) so the map keeps
   loading and pictures keep coming. With no fallback it draws as a striped box.
3. Carry on. Do not wait for an answer, and do not write the piece yourself in your map's crate.

Ask for a **setting** on an existing piece before a new piece, and a shared piece before a map-only one. Original
designs only: describe the thing, never another game's asset.

## The format

```
### KR-<map>-<nn>: <proposed id> (<piece | setting | tool | paint>)
- **Status:** open
- **By / date:** <agent>, <YYYY-MM-DD>
- **Map / where:** <map id>, <zone or dressing file>
- **What:** one or two sentences: what it draws, how it is placed (Box, Path, Area), what collides.
- **Why:** what the map lacks without it, and why no existing piece or setting does it.
- **Sample settings:** `{ "slats": 9, "drift": 0.7 }` with the range you expect for each.
- **Size:** default and the smallest and largest you would place.
- **Picture:** `art/mocks/maps/<map>/requests/<file>.png` (a blockout sketch or a kit sheet of the nearest piece).
- **Placeholder meanwhile:** `fallback: "<kit id>"` (or "striped box"), used on <n> pieces.
- **Other maps that would use it:** <ids, or none known>.
```

The pipeline agent adds, as it goes:

```
- **Status:** batched into `<shared id>` (batch B-<nn>) | approved by the user <date> | building | landed in
  <commit>, kit_rev <rev> | declined: <why>, use `<kit id>` with `<settings>`
```

States: `open` → `batched` → `approved` → `building` → `landed`, or `declined` at any point. When a request lands,
the map's data needs no change; the agent removes the `fallback` field, looks at the picture again and tunes the
settings it guessed.

## Batches (the pipeline agent)

One line per batch: the shared ids it builds, the requests it answers, the user's approval, the commit.

| Batch | Builds | Answers | Approved | Landed |
|---|---|---|---|---|
| (none yet) | | | | |

## Requests

### rimewell

(none yet)

### plumb_line (SKYFOOT)

(none yet)

### hullfall

(none yet)

### hollow_sun

(none yet)

### lantern_reef

(none yet)

### opaline

(none yet)

### harbour_yard and harbour_front

(none yet)

### charter_cross

(none yet)

### fleet (biomes, chunks, base buildings)

(none yet)
