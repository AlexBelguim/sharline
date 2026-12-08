# Rimewell: concept-art prompts (for the local Krea2 model)

**Status: a proposal, not rendered yet.** Five prompts for a later batch with `tools/comfy_gen.py`. They describe the map
in `MAP.md` (see `plan.png` for where everything is). Suggested size 1536 × 864 (16:9) unless noted; try three or four
seeds each.

Notes for the batch:
- Every prompt carries the style line: stylized, flat cel-shaded colours, bold black ink outlines, bright daylight,
  saturated but calm palette, no text.
- The robot frames are small figures here. Describe them as humanoid robots in tactical gear (rigs, backpacks), never as
  people.
- Kelvin (prompt 5) is an original design. Keep the description as written so it does not drift toward another game's
  robot.
- Do not write "tile" or "tileable" in any of these (Krea2 draws literal tiles).

```bash
python tools/comfy_gen.py --w 1536 --h 864 --seed 1 --out design/maps/ice_station/concepts/01_key_art.png --prompt "<prompt 1>"
```

## 1. Key art: the establishing shot

Stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm palette, no text. A wide
establishing shot of a polar research station on a high ice shelf on a frozen moon, seen from out on the flat sea ice
below at eye level, looking south. In the left foreground a red icebreaker ship lies frozen into the sea ice, listing
slightly, its white superstructure and tall mast crusted with frost, broken ice slabs piled against its bow. Behind it a
twelve-metre ice cliff with blue-white faces and a cave mouth glowing pale blue at its foot. On top of the shelf: a ring
of six boxy red-orange modules standing on steel stilts joined by enclosed walkway tubes, a tall safety-yellow lattice
drill derrick with a red beacon at its crown and soft steam rising from beside it, and further back on a violet-brown
rock knoll a big cream radar dome with a coral stripe. Snow is cream in the sun and periwinkle blue in the long shadows,
with white wind-carved ridges outlined in ink. The sun is low on the right with a faint ring halo and two bright sundogs
beside it; the sky is deep cobalt fading to pale turquoise, and a huge banded planet hangs over the horizon. Far to the
west a bright white wall of blowing snow is rolling in. Three small humanoid robot figures in tactical rigs and
backpacks cross the sea ice toward the ship. Long violet shadows, crisp shapes, calm colours.

## 2. Bird's-eye view: the layout

Stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm palette, no text. A high
bird's-eye view, looking straight down at about sixty degrees, over a whole polar research station on an ice shelf, like
a clean illustrated map. In the middle a safety-yellow drill hall with a lattice derrick casting a long shadow, two
rust-orange steaming brine pits beside it and a pipe rack. North of it a ring of six red-orange modules on stilts joined
by grey walkway tubes, with snow drifts beneath them. A packed-snow road marked with small red flags loops around the
station, and a tracked snowcat towing three sledges drives along it leaving twin ruts. To the west a field of deep blue
crevasses crossed by snow bridges and orange ladders, and a blue power hall beside four round white fuel tanks in a snow
berm. To the south-east a violet rock knoll with a cream radar dome on top and a winding road. To the east a long groomed
snow runway with red marker flags and a silver cargo plane with an orange tail slewed off it, its wing tip buried, and a
grey arched hangar. Along the north edge the shelf ends in an ice cliff, and below it flat pale-cyan sea ice with long
pressure ridges, dark-teal refrozen cracks, and a red icebreaker frozen in. Patches of glossy pale-blue glare ice on the
snow. Cream sunlit snow, periwinkle shadows, every shape crisply outlined.

## 3. Player-eye view: the Undercroft at the Stilts

Stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm palette, no text. A
first-person view at eye height, standing in the snow beneath a cluster of red-orange research modules raised on thick
steel stilts, about three and a half metres overhead, their undersides grey with pipes and insulated ducts and icicles
hanging from the edges. Between the stilts the view opens toward a safety-yellow drill hall forty metres away with a tall
lattice derrick behind it and a red beacon at the top. A rope hand line on short posts runs from the stilts toward the
drill hall, with small warm-yellow storm lamps every few metres. The snow is cream in the low sunlight and periwinkle blue
in the shade under the modules, with wind-carved ridges and the deep twin ruts of a snowcat track crossing the foreground.
A stack of wooden crates and two oil drums with snow caps on their tops, an orange survival drum half buried with a tall
flag. Bright deep-blue sky, long violet shadows, clean shapes, calm colours.

## 4. Player-eye view: the ice caves

Stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm palette, no text. A
first-person view at eye height inside a wide ice cave under a polar ice shelf. The walls and the low ceiling are smooth,
faceted blue ice in clean flat bands, from pale sky-blue near the openings to deep navy in the far tunnel. A crack in the
ceiling ahead lets a bright shaft of daylight fall onto the cave floor, with fine snow drifting in it. Thick pillars of
frozen brine stand like twisted columns, ochre-tinted at their bases. Clusters of angular glowing white-blue crystals
grow from the walls and give a soft light. To the right a curtain of long icicles hangs across a side passage. A frayed
rope hand line with a few unlit lamps runs along the left wall into the darkness, and an abandoned orange sledge with a
blue tarp lies against it. The floor is packed snow and glassy ice. Cool, calm, readable shapes with crisp ink outlines.

## 5. Set piece: the core pull

Stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm palette, no text. A
dramatic wide view of a drill floor inside an open-roofed safety-yellow drill hall on a polar ice shelf, the moment a
long steel core barrel is hoisted up a lattice derrick. Amber warning beacons flash, bright white steam bursts from vents
in the floor and from rust-orange brine pits outside the open roller door, and a shaft in the middle of the floor drops
away into deep blue. Rising out of the shaft in an open steel lift cage comes a heavy six-legged maintenance robot shaped
like a broad squat barrel on short thick legs, painted in yellow and black hazard stripes, with one big round sensor lamp
on its front, a folded hoist arm, a short heat lance, and a heat exchanger on its back glowing orange. Two four-legged
robot dogs with snow-plough blades on their chests flank the cage. In the foreground two humanoid robot figures in tactical
rigs take cover behind a pipe rack. Through the open roof the sky is bright cobalt with a huge planet, and at the far edge
a white wall of blowing snow is approaching. High contrast between the warm yellow hall and the cool blue sky, crisp
shapes, calm colours.
