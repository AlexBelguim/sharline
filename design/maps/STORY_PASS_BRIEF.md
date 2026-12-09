# The story pass: brief for a map's story layout

The user's rules are in `art/DIRECTION_LOG.md` 66-69. Read them first; they win over this brief. RIMEWELL is the pilot
(`design/maps/ice_station/STORY_LAYOUT.md`, being written alongside; if it exists when you start, reuse its research
and its "real place test", and keep the same document shape).

## What the user wants, in their words

- "the rimewell map make no sense to me? like those ramps are massive, also there is random crap all over, it should
  more like points of interest that make sense, a road around stuff a perimeter, a watch tower etc ... like stuff needs
  to have a story behind it why it is there ... like in escape from tarkov"
- "maps should also take that into account that you dont want everyone to have visibility on everything like building
  and terrain need to limit what you can spot where, like there can be some sniper nests but those need to be like
  points of interest"
- "how they fill the maps like the various smaller point of interest all over, how they make it not feel empty"
- "intentionally built by people and not like a 'game map' ... like how paintball field feel"
- "sometimes it can be like a stranded truck or something or like a random hobo camp but it needs to feel like
  something with a story behind it not like a random crate you think how the fuck did this get here"

## Research (web search; principles only, designs stay original, CLAUDE.md)

Arc Raiders' and Escape from Tarkov's maps first (also Hunt: Showdown, DayZ, level-design talks), for: environmental
storytelling, points of interest big and small and how densely they sit, how space between them is kept from feeling
empty, sightlines, sniper spots and their counters, weather and fog, roads and perimeters, extracts in the story. Then
real places like your map's (the real-world equivalent of its site: a dam and canyon town, a crash site in a forest, a
space-elevator base in a desert, an underwater habitat, a cruise ship, a container port) and how they are laid out.
Put a short summary with links in your doc.

## Deliverables (in the map's design folder, `design/maps/<folder>/`)

1. `STORY_LAYOUT.md`:
   - the site's story (who built it, why there, what happened, who is there now, why players drop in), tied to the
     lore (`design/systems/CANON.md`, `CAMPAIGN_LORE_BIBLE.md`);
   - every major point of interest: its story, contents, reason to go (loot, extract, upgrade), cover as objects that
     belong there, rough size;
   - small points of interest between them (a stranded truck, a squatters' camp, a crashed drone, a cache): a one-line
     story each, contents, size, and the spacing rule so open ground is crossed past something now and then but still
     reads open;
   - connections: roads and paths (used, abandoned), the perimeter (fence, gates, checkpoints, towers), utilities;
   - sightlines: where buildings and terrain block views, the deliberate long lanes, a rough longest view per zone;
     weather phases (fog, rain, dust, snow; whatever fits the map) and how far you see in each; clear weather must not
     open the map;
   - sniper nests: few, each a point of interest with a story, a limited view cone, a known way up, and a counter;
   - the big shapes today (ramps, berms, slabs, walls): what each is, why that size, or that it goes;
   - gameplay: spawns, extracts (the frame-upgrade extract, `design/systems/FRAME_UPGRADES.md`), loot tiers, routes,
     rotations; keep or improve today's goals and say what changes;
   - the "real place test" checklist, and what fails it today;
   - what to remove from today's map, what to keep;
   - how to build it with MAP_KIT (`design/systems/MAP_KIT.md`: placed pieces for story objects; scatter only for
     natural ground detail) and the kit pieces it needs that the kit does not plan (the user approves each request);
   - questions for the user, each with a recommendation.
2. `story_plan.svg` + `story_plan.png`: a to-scale top-down plan in the style of the folder's existing plan (labels,
   points of interest big and small, roads, perimeter, utilities, spawns, extracts, routes, sniper nests with view
   cones, blocked views and long lanes, open zones). Render the PNG with any local tool, or draw it with a small
   Python/PIL script.
3. `story_before_after.png`: today's top-down capture (`art/mocks/maps/<map>/capture/top.png`, or `bird.png`) beside
   the plan.

## Rules

- Design only: do not edit `game/`, any code, or other maps' folders. Do not run the game or cargo. Five art agents and
  others are working in `game/` right now.
- Look at the map's current code to understand today's layout (`game/crates/maps/<map>/sim/src/`, its data in
  `game/assets/data/new_maps/`), read only.
- Commit only your files (`git add` by path; check `git diff --cached --stat`), message `design: <MAP> story layout`,
  ending with the Co-Authored-By line your brief gives. Never push.
- Final report: the story in five lines, the points of interest (major and small), the picture paths, what changes
  for gameplay, the kit pieces needed, the questions.
