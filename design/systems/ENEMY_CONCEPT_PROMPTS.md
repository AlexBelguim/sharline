# Enemy concept-art prompts (Krea2)

**Status: a proposal, not rendered.** One prompt per machine type and per boss in `design/systems/ENEMIES.md`, for the
local Krea2 model. Nothing here has been run.

How to use them (when the user says so):

- The wrapper is `tools/comfy_gen.py` (Krea2 Turbo, 8 steps, cfg 1, no LoRAs). A wide frame suits a turnaround: 1792 ×
  1024, as the player-robot sheets used (`art/briefs/player_robots/_src/generated_log.jsonl`).
- Run ComfyUI only for the job and stop it after: it holds about 12 GB of VRAM. Run it through the host agent's GPU slot.
- Never write "tileable" in a prompt (Krea2 draws literal tiles).
- The style is the **ink and cel** look the user picked for Harbour Yard (DIRECTION_LOG 48), with the calmer
  saturation of DIRECTION_LOG 46: the environment and enemies stay calmer than candy.
- Every design is original. The prompts describe our own shapes and name no game, film or company. Seeds that drift
  toward a known design are rejected, as for the player robots.
- The machines share one palette (ENEMIES B1): off-white or bone shells, safety-orange working parts, graphite joints,
  and a sensor light. The prompts draw the sensor **teal** (the idle colour), so sheets compare evenly.
- For the Unlinked frames (robot frames): no antenna or crest on top of the head, and nothing floating over it (the
  game may draw effects there), as the player-robot briefs ask.

---

## Machines

### HOUND (quadruped hunter)

Character turnaround sheet of one original four-legged robot shown three times side by side at the same size: a front
three-quarter view, an exact side profile facing left, and a view from directly behind, the whole machine in frame
from its feet to its antenna tip. A shoulder-heavy dog-sized security machine built like a bulldog: a wide, boxy chest
shell, a narrow waist, a low wedge-shaped head with one horizontal glowing teal sensor bar across its face, a squat
battery hump on its back with a short whip antenna, and a compact twin-barrel gun pod on a small turret ring behind the
head. Four thick jointed legs, the front knees bending forward and the back hocks bending backward, ending in wide
padded feet. Off-white bone shell plates with clean panel seams, safety-orange gun pod and feet, graphite joints and
leg struts, a small orange stripe along its flank. Chunky, readable silhouette, no thin parts, standing alert with its
head slightly lowered. Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm palette,
character turnaround sheet, plain light background, no text.

### SKITTER (swarm drone)

Character turnaround sheet of one small original robot critter shown three times side by side at the same size: a
front three-quarter view, an exact side profile facing left, and a view from directly behind, with a second small
group of four identical ones scurrying in a row underneath for scale and attitude. A football-sized round body like a
seed pod covered in short blunt studs, carried on six springy jointed legs bent like a crouching spider's, with a
single round teal lamp on top. Graphite body, safety-orange legs, an off-white band round its middle. Cute but
menacing, chunky and readable even tiny. Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated
but calm palette, character turnaround sheet, plain light background, no text.

### LOOKOUT (spotter drone)

Character turnaround sheet of one original hovering drone shown three times side by side at the same size: seen from
the front three-quarter and slightly below, an exact side view, and a view from directly above. A flat cross-shaped
body with a large ducted fan in a thick ring at each of its four corners, a big single round camera lens on a gimbal
hanging under its middle like an eye, and a rectangular searchlight beside the lens throwing a soft teal beam. Bone
shell, safety-orange fan rings, graphite gimbal and frame, a small number plate shape with no readable marks. Compact,
sturdy, clearly a working municipal drone. Stylized, flat cel-shaded colours, bold black ink outlines, bright,
saturated but calm palette, character turnaround sheet, plain light background, no text.

### PICKET (sentry post)

Character turnaround sheet of one original stationary sentry machine shown three times side by side at the same size:
a front three-quarter view, an exact side profile, and a view from directly behind. A squat tripod post about chest
high, with a short twin-barrel gun on a slow turntable sitting behind a big curved front shield plate; a single round
teal eye looks out through a slot in the plate. At the back, a boxy power unit with deep cooling fins that glow a soft
orange. Off-white shield plate with a few dents and hazard stripes on its edges, safety-orange tripod feet, graphite
gun and turntable. Heavy, planted, chunky silhouette. Stylized, flat cel-shaded colours, bold black ink outlines,
bright, saturated but calm palette, character turnaround sheet, plain light background, no text.

### TRESTLE (heavy walker)

Character turnaround sheet of one very large original walking machine shown three times side by side at the same
size, with a small human-sized robot silhouette standing beside it for scale (it is about 4.5 metres tall): a front
three-quarter view, an exact side profile, and a view from directly behind. It walks on two tall A-frame legs that
swing past each other like a striding stepladder, each ending in a big flat stomp foot. From the apex of the legs
hangs a boxy cargo body shaped like a site office, with a rack of six short mortar tubes on its back and a tall sensor
mast on top ending in a lamp head with a teal light. Bone body panels, safety-orange mortar tubes and feet, graphite
legs with yellow-and-black hazard stripes at the knees. Industrial, huge, slow, clearly readable. Stylized, flat
cel-shaded colours, bold black ink outlines, bright, saturated but calm palette, character turnaround sheet, plain
light background, no text.

### PLOW (shielded pusher)

Character turnaround sheet of one original tracked road-clearing machine shown three times side by side at the same
size, with a small human-sized robot silhouette beside it for scale: a front three-quarter view, an exact side
profile, and a view from directly behind. A low, wide body on two chunky tracks, a huge curved plough blade across the
whole front, dented and striped diagonally in orange and white, a small armoured cab with a bar of teal lamps, a short
exhaust stack, and a round coolant tank strapped to its back deck beside a folded tripod gun. Bone body, safety-orange
blade stripes and tank, graphite tracks. A moving wall, heavy and stubborn. Stylized, flat cel-shaded colours, bold
black ink outlines, bright, saturated but calm palette, character turnaround sheet, plain light background, no text.

### LONGSIGHT (sniper)

Character turnaround sheet of one tall, slender original machine shown three times side by side at the same size,
with a small human-sized robot silhouette beside it for scale (it is about 3 metres tall): a front three-quarter view,
an exact side profile, and a view from directly behind. It stands on three long, thin but sturdy jointed legs; its
neck is a long rail-gun barrel held level, with a small boxy sensor head with a teal lens near the muzzle end, and at
the back of its body a round glass capacitor bulb that glows like a lantern. Bone shell, a safety-orange band round the
barrel, graphite legs. Patient, poised, elegant but mechanical. Stylized, flat cel-shaded colours, bold black ink
outlines, bright, saturated but calm palette, character turnaround sheet, plain light background, no text.

### CRADLE (nest and fabricator)

Character turnaround sheet of one large original stationary fabricator machine shown three times side by side at the
same size, with a small human-sized robot silhouette beside it for scale: a front three-quarter view, an exact side
view, and a view from directly behind. A big rounded drum lying on its side like a cement mixer, anchored by four
stubby legs, with three tall vent stacks on top letting out soft white steam, a round hatch at one end with an orange
rim and a teal light over it, and two thin jointed repair arms with welding tips folded at its sides. A few tiny
round six-legged robot critters cling near the hatch. Bone drum, safety-orange hatch rim and stacks, graphite legs and
arms. Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm palette, character
turnaround sheet, plain light background, no text.

### LAMPREY (aquatic hunter)

Character turnaround sheet of one long original underwater maintenance drone shown three times at the same size,
stacked one above the other because it is long: a side view, a top view, and a front three-quarter view of its head
rising out of a flat patch of water. A serpentine body of five round armoured segments joined by flexible rings,
finned along its length, ending in a blunt head with a single big teal lamp eye and two small grabber arms; a line of
small teal lights runs along its back. Bone segments with safety-orange bands, teal fins, graphite joints. Sleek,
eerie, clearly a machine. Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm
palette, character turnaround sheet, plain light background, no text.

---

## Bosses

### THE STEVEDORE (Harbour, Unlinked)

Character turnaround sheet of one original robot boss shown three times side by side at the same size: a front
three-quarter view, an exact side profile facing left, and a view from directly behind, full body in a relaxed stance,
the whole figure in frame. A broad, heavy humanoid robot rebuilt from a port loading machine, about 1.9 metres tall:
its left arm is replaced by a big cargo hook launcher with a coiled heavy chain, its right hand is a normal five-finger
robot hand, a hi-vis vest is welded onto its chest as plates, and a yard hard hat is bolted onto its head with one
amber work lamp on the front. The head is a simple rounded visor with no face and nothing on top. Safety yellow,
rust-orange and graphite, scuffed and patched, with reflective stripes. Strong, slow, menacing. Stylized, flat
cel-shaded colours, bold black ink outlines, bright, saturated but calm palette, character turnaround sheet, plain
light background, no text.

### THE ROADCREW: FLAGMAN, TARMAC and CONE (Landfall Valley, Unlinked)

Character turnaround sheet of three original robot characters who belong together as one road-work gang, standing
side by side at the same scale, each shown once from the front three-quarter and once from directly behind, all full
body and in frame. All three are humanoid robots in road-crew orange with reflective silver stripes and graphite
joints, with simple visor heads and nothing on top of their heads. On the left, the leader FLAGMAN, medium build, holds
a round stop-and-go road sign on a pole as a shield in his left hand and a heavy pistol in his right. In the middle,
TARMAC, the heaviest, carries a backpack tank with a hose and a spray nozzle, dark tar stains on his legs. On the
right, CONE, slim and quick, has a traffic cone welded on top of his head as a helmet and carries a long rifle. A
mischievous, confident gang. Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm
palette, character turnaround sheet, plain light background, no text.

### KILN (canyon_reactor, Caretaker prime)

Character turnaround sheet of one huge original six-legged machine shown three times side by side at the same size,
with a small human-sized robot silhouette beside it for scale (it is the size of a van): a front three-quarter view, an
exact side profile, and a view from directly behind. A low reactor-servicing crawler on six sturdy jointed legs, its
back a stack of cylindrical fuel-rod sleeves glowing warm orange through slotted vents, two long manipulator arms
ending in heavy gripper claws, and a round heat-shield face with a single wide teal visor. Cream ceramic armour
plates scorched dark at their edges, safety-orange warning chevrons, graphite legs, a faint heat shimmer drawn as
simple wavy lines above it. Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm
palette, character turnaround sheet, plain light background, no text.

### ASCENDER (tether_base, Caretaker prime)

Character turnaround sheet of one large original climbing machine shown three times side by side at the same size,
with a small human-sized robot silhouette beside it for scale: a front three-quarter view, an exact side view, and a
view from directly below. Its body is a thick ring that clamps round a vertical cable with big rubber rollers inside
the ring; three long jointed landing legs unfold downward from the ring; two cargo bay doors sit in the ring's sides;
a band of small teal lights runs round the ring. White aerospace panels with orange and black hazard stripes, graphite
legs and rollers, a short section of the thick cable passing through the ring. Precise, engineered, imposing.
Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm palette, character turnaround
sheet, plain light background, no text.

### THE SHEPHERD (colony_wreck, Caretaker prime)

Character turnaround sheet of one very tall original forest machine shown three times side by side at the same size,
with a small human-sized robot silhouette beside it for scale (it is about 6 metres tall): a front three-quarter view,
an exact side profile, and a view from directly behind. A narrow body held high on four long, thin but strong jointed
legs, like a walking survey mast; on top a crooked cluster of loudspeaker horns, and hanging in front a lamp that
swings like a lantern with a teal glow. Moss, vines and small ferns grow over its weathered bone and faded orange
plates; graphite legs. Calm, ancient, watchful. Stylized, flat cel-shaded colours, bold black ink outlines, bright,
saturated but calm palette, character turnaround sheet, plain light background, no text.

### RIME (ice_station, Unlinked)

Character turnaround sheet of one original robot sniper boss shown three times side by side at the same size: a front
three-quarter view, an exact side profile facing left, and a view from directly behind, full body standing with a long
rifle held low, the whole figure in frame. A lean humanoid robot about 1.75 metres tall in white and pale grey
camouflage armour plates with frost crusted on the edges, a hood made from a weather tarp pulled over its head and
shoulders, and a single cold pale blue round lens for a face; nothing on top of the head. It carries a long bolt-action
rifle with a bulky thermal scope and the barrel wrapped in white cloth strips. Quiet, patient, cold. Stylized, flat
cel-shaded colours, bold black ink outlines, bright, saturated but calm palette, character turnaround sheet, plain
light background, no text.

### THE PURSER (cruise_liner, Caretaker prime)

Character turnaround sheet of one original humanoid service robot shown three times side by side at the same size: a
front three-quarter view, an exact side profile facing left, and a view from directly behind, full body standing
upright and very correct, the whole figure in frame. An elegant, slim hospitality robot about 1.85 metres tall in a
white-and-gold purser's uniform made of hard shell plates, with gold epaulettes and buttons, white gloved five-finger
hands, and a smooth oval face with a simple teal light-strip smile; nothing on top of the head. It holds a large round
silver serving tray like a shield in one hand and a short pump shotgun in the other. Polite, eerie, immaculate.
Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm palette, character turnaround
sheet, plain light background, no text.

### UNDERTOW (deep_city, Caretaker prime)

Character turnaround sheet of one huge original underwater maintenance machine shown three times side by side at the
same size, with a small human-sized robot silhouette beside it for scale: a front three-quarter view, an exact side
profile, and a view from directly behind. A big round diving-bell body with four round portholes glowing teal from
inside, four heavy jointed grabber arms, short thick legs, a large valve wheel on its back and a coil of thick hose
over one shoulder. Bone and safety-orange plates crusted with barnacles and patches of rust, graphite arms. Slow,
massive, deep-sea. Stylized, flat cel-shaded colours, bold black ink outlines, bright, saturated but calm palette,
character turnaround sheet, plain light background, no text.
