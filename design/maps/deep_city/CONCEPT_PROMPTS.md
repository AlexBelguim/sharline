# TIDEGLASS (deep_city): concept-art prompts

**Status: a proposal.** Five prompts for the local Krea2 model, to be rendered in a later batch (not rendered yet). They
follow `MAP.md`'s art direction: ink and cel, bright, the water a colour and never a darkness, environments calmer than
the players. Every design in them is original; other games and films are mood only.

How to run one (ComfyUI on 127.0.0.1:8188; stop it again after the batch):

```bash
python tools/comfy_gen.py --prompt "<prompt>" --out "F:/git/val etf/design/maps/deep_city/concepts/<file>.png" --w 1536 --h 864 --seed 1
```

Wide shots at 1536 × 864; the bird's-eye view can be 1344 × 1344. Try three or four seeds each. Robots in a shot must
read as fully mechanical frames in tactical gear, small in the frame, with no halo over their heads.

## 1. Key art: the establishing shot (`01_key_art.png`)

Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm palette, no text. A wide
establishing view of an underwater city on the floor of a shallow, crystal-clear tropical sea, seen from slightly above
the seabed. In the middle stands a huge glass dome on a white concrete ring, its glass panes held in a lattice of white
frames with a teal band, glowing warm yellow from a park inside with round green trees and a pond; from the top of the
dome a slim glass lift tube rises straight up through the turquoise water to a small orange buoy at the bright rippled
surface far above. Glass tubes on short stilts run out from the dome like spokes to smaller domes: one glowing leaf
green, a cluster of little coral-pink domes, and a long low blocky building half sunk into a coral reef. Soft
hard-edged sunbeams slant down through the water, flat two-tone caustic light patterns ripple over the cream sand.
Colourful coral bommies in coral pink, violet and sun yellow, swaying olive kelp on the left, a school of small yellow
and blue fish curving over a tube, a manta ray gliding high in the water. The water fades in clean flat bands from
bright aqua near the surface to turquoise to sea blue at the horizon, never dark. Two small robot frames in tactical gear
walk across the sand toward the city, tiny in the frame, with a trail of bubbles. Peaceful, inviting, adventurous mood.

## 2. Bird's-eye cutaway (`02_birdseye_cutaway.png`)

Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm palette, no text. A high
three-quarter bird's-eye view looking down through clear turquoise water onto a whole seabed city laid out on white
sand, like a clean isometric diorama. In the centre a large glass dome with its glass cut away to show the park inside:
lawn terraces, round trees, a round pond with a small island and a glass lift cage in the middle, a ring of two-storey
shop fronts with a balcony walkway around the inside edge. Four straight glass tubes on stilts lead out from it to: a
green-glowing greenhouse dome with tall vertical racks of grow trays in the north-west; a long low lab building set into
a pink and violet coral reef in the north; a cluster of seven small coral-coloured habitat domes joined by short tubes
in the north-east; a long hangar in the south with an open rectangular pool of water in its floor and a stubby yellow
and navy submarine floating in it. Further out: a flooded barrel-roofed hangar with an orange research sub inside, an
industrial plant with orange stacks and white bubble plumes rising from black rock vents, a pipeline across the sand, a
large old cargo submarine wreck lying on its side at the edge where the sand drops into deep blue, a dark green kelp
forest along the left edge, circular fish-farm nets. A faint ring tunnel is visible under the sand around the central
dome. Sunlight caustics everywhere, cheerful and readable like a game map.

## 3. Player-eye view: inside the Commons (`03_player_commons.png`)

Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm palette, no text. A first-person
eye-level view from a raised balcony walkway inside a huge glass dome on the seabed, looking across an indoor park. Below,
grassy terraces with low stone walls, round green trees and pink blossom trees, park benches, lamp posts, a small café
kiosk with a striped awning and a robot mower parked on the lawn. In the middle, a round pond with four wooden
footbridges leading to a small island, where a slim lift cage of white steel and glass rises toward the apex of the
dome, a yellow lift car waiting at the bottom with its doors open. Above everything the dome's glass lattice of white
ribs and teal bands, and through the glass the sea: bright turquoise water, sunbeams falling at an angle, a school of
coral-coloured fish drifting past, the wobbling bright surface far above. Warm yellow lamp light inside mixed with the
blue light from the sea, coloured soft shadows. A thin zipline cable runs from the balcony down to the island. Calm,
sunny, slightly abandoned but well kept.

## 4. Player-eye view: on the seabed (`04_player_seabed.png`)

Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm palette, no text. A first-person
eye-level view standing on cream sand on the sea floor, looking along a big pipeline laid on concrete saddles that
leads toward an underwater city. To the right a glass tube on short stilts crosses overhead, with a lit corridor inside
it and a teal stripe along its frames; you could walk under it. Ahead, a tall wall of white bubbles rises from a
manifold on the sand, partly hiding the way on, and beyond it the glowing glass dome of the city and its lift column
reaching up toward the light. On the left, a coral bommie in pink and sun yellow with a sea fan and an anemone, and a
half-buried yellow cargo capsule with a blinking beacon and a crust of small corals. The water is bright aqua close
up and fades in clean flat bands to sea blue at about seventy metres, never dark. Sunbeams slant down, caustic light
patterns ripple over the sand and the pipe, small fish dart away. The view feels quiet, a little exposed, adventurous.

## 5. Set piece: the Mule docks (`05_setpiece_mule.png`)

Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm palette, no text. Inside a large
underwater hangar with a white steel roof and big ribbed walls, a stubby yellow and navy cargo submarine surfaces in a
rectangular moon pool cut into the concrete floor, water foaming white around its rounded hull, its short sail rising
with a round hatch open on top. A yellow gantry crane on rails spans the pool and is lowering its spreader onto a yellow
cargo capsule strapped to the sub's flat deck. Around the pool's edge: tyre fenders, bollards, orange life rings,
lashing cages, crates and tall orange dive lockers along the wall, amber warning beacons spinning, a raised office
mezzanine with windows. Through the pool's water you can see down into the bright blue sea below the floor and the
channel the sub came in by. Three small robot frames in tactical gear take cover behind crates at the pool's edge,
facing each other across the water, one running for the sub's hatch. Strong warm hangar light, blue light glowing up
from the pool, coloured soft shadows. Tense but colourful, a clear moment of a game.
