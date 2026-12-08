# CHARTER CROSS (the capital city centre): concept-art prompts

**Status: proposal v0.2.** Prompts for the local Krea2 Turbo model in ComfyUI (`tools/comfy_gen.py`, no LoRAs). Each
is one paragraph and carries the style line the project uses for ink-and-cel concepts (DIRECTION_LOG 48). Places and
colours follow `MAP.md` (sections 4 and 12). Original designs only: no other game's landmarks, layouts or logos, and no
real city's skyline.

The map is set **at night** (DIRECTION_LOG 59). Prompts 1-6 were written for v0.1's golden hour and are kept for forms
and surfaces. Prompt 2N is the night target. A new night prompt should follow 2N: it replaces "bright daylight" with
"a bright readable night", sets a deep blue sky that is never black, makes the moon the cool key light, and lets the
city's emissive lights carry the rest.

**Rendered** (one seed each, 2026-12-08), in `art/mocks/maps/capital_city/concepts/`:

| # | File | Size |
|---|---|---|
| 1 | `01_street_boulevard.png` | 1536 × 864 |
| 2 | `02_square_skyline.png` | 1536 × 864 |
| 2N | `02_square_skyline_night.png` (v0.2, the night target) | 1536 × 864 |
| 3 | `03_metro_station.png` | 1536 × 864 |
| 4 | `04_lattice_lobby.png` | 1536 × 864 |
| 5 | `05_skyway_terrace.png` | 1536 × 864 |
| 6 | `06_birds_eye.png` | 1536 × 1024 |

Command: `python tools/comfy_gen.py --prompt "<paragraph>" --out <file> --w 1536 --h 864 --seed 11 --steps 8`.
Signs are asked for without text: Krea2 writes made-up words onto any sign it draws otherwise.

The style line, in every prompt: *stylized, flat cel-shaded colours, bold black ink outlines, bright daylight,
saturated but calm palette, clean graphic shapes, no text, no letters, no logos.*

## 1. Street level: Charter Boulevard and the Queue

A first-person view at eye height standing in the middle lanes of a wide futuristic city boulevard in a capital city
centre, looking along it toward a sunlit plaza, stylized, flat cel-shaded colours, bold black ink outlines, bright
daylight, saturated but calm palette, clean graphic shapes, no text, no letters, no logos. A long line of abandoned
small white driverless cars and two rounded pale-yellow buses stands neatly along the kerb as if queuing, some doors
left open, suitcases and a dropped backpack beside them. Rows of blue-and-white striped crowd-control barriers and
grey concrete water barriers funnel the lanes. A green median strip with round trees runs down the middle. On both
sides, four-storey shophouses with awnings in mustard, plum and sage: some shopfronts open and lit, others closed
behind ribbed grey roller shutters. Behind them, sleek pale glass skyscrapers rise high, with crisp white mullion
bands and setbacks, one tall white tower and one orange-glass tower framing the end of the street. A raised concrete
light-rail viaduct with a red two-car train crosses over the boulevard ahead on slim piers. A gantry of large blank
glowing screens spans the street before the plaza. Warm late-afternoon sun from the left, long violet-blue tower
shadows striping the asphalt, a pale blue sky with a large pale moon low over the towers, quiet and empty, readable
shapes for a shooter's play space.

## 2. The plaza and the skyline: Assembly Square

A wide establishing view across a large paved civic plaza in the centre of a futuristic capital city, seen from
slightly above head height, stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but
calm palette, clean graphic shapes, no text, no letters, no logos. In the middle stands a tall slender cream stone
monument on a round stepped plinth, with two round fountain basins beside it. On the left, a long low civic hall in
warm white stone with a golden dome and a colonnade; on the right, a grand transit hall with a curved glass barrel
vault roof over tall arched windows and a flat canopy over its doors, where a neat queue of small abandoned white cars
and pale-yellow buses has stopped, with luggage left on the paving. Lines of blue-and-white crowd barriers mark lanes
toward the hall's doors. Behind and around the plaza rises the skyline: a very tall slim white skyscraper with a
stepped crown, a shorter tower of orange glass, a lattice-patterned office tower, a slim hotel tower with a terrace
on its podium, and many pale glass towers in teal and white bands with crisp setbacks. A glass sky bridge links two
podium roofs high over a street. Warm late-afternoon light, long violet-blue shadows from the towers across the
plaza, a pale blue sky with a large pale ringed moon, calm and empty, a strong sense of scale.

## 2N. The plaza at night: Assembly Square (DIRECTION_LOG 59: the map is set at night)

A wide establishing view across a large paved civic plaza in the centre of a futuristic capital city at night, seen
from slightly above head height, stylized, flat cel-shaded colours, bold black ink outlines, a bright readable night,
saturated but calm palette, clean graphic shapes, no text, no letters, no logos. A deep blue night sky, never black,
with a large pale moon lighting the paving in cool blue-violet; the city's own lights do the rest. In the middle stands
a tall slender cream stone monument on a round stepped plinth, washed by warm uplights, with two round fountain basins
lit from below in teal. On the left, a long low civic hall in warm white stone with a golden dome glowing softly and
a lit colonnade; on the right, a grand transit hall with a curved glass barrel vault roof glowing warm from inside,
tall arched windows lit gold, a flat canopy over its doors, where a neat queue of small abandoned white cars and
pale-yellow buses has stopped with their headlights still on, luggage left on the paving. Lines of blue-and-white
crowd barriers. Behind rises the skyline: a very tall slim white skyscraper with a lit stepped crown, a shorter tower
of orange glass glowing like an ember, a lattice-patterned office tower, a slim hotel tower with a lit terrace, and
many glass towers with scattered warm and cool lit windows in bands. A gantry of large glowing screens in soft amber
spans the street into the plaza, and a glass sky bridge glows between two podium roofs. Street lamps throw warm
pools of light, a narrow side street is dark between two buildings, a small searchlight drone hangs in the air with a
pale beam, a red light-rail train crosses on a viaduct in the distance with lit windows. Calm and empty, high
contrast between the lit shapes and the cool night, readable shapes for a shooter's play space.

## 3. The metro station: Charter Square

An interior view of a clean futuristic underground metro station platform, seen at eye height from one end of a
wide island platform, stylized, flat cel-shaded colours, bold black ink outlines, bright even light, saturated but
calm palette, clean graphic shapes, no text, no letters, no logos. The walls are covered in large flat tiles in cream
and warm ochre with a thick ochre stripe at head height; the ceiling is a gentle vault with long bright light strips.
Along both platform edges run glass platform screen doors in slim white frames. On one side a sleek red metro train
stands with its doors open and its interior lit; the other track is empty and dark. Benches, round columns clad in
ochre tiles, a stair and escalators rising to a ticket hall above, a few abandoned suitcases and a dropped jacket on
the floor, blank digital boards glowing pale blue. Slight grime at the edges, calm and empty, readable cover for a
close-quarters fight.

## 4. An enterable building: the Lattice Tower lobby

An interior view of the ground-floor lobby atrium of a futuristic corporate office tower, seen at eye height from
the revolving doors, stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm
palette, clean graphic shapes, no text, no letters, no logos. A three-storey atrium with white floors and pale wood
accents; a long curved reception desk in white with a sage stripe; a glass scenic lift in a slim white frame rising
beside open mezzanine balconies of floors two to four with glass balustrades and desks visible behind them; big
planters with round trees; low lounge sofas in mustard and plum; turnstile gates with small glass flaps. Tall windows
on one side look out on a street with abandoned cars and a raised light-rail viaduct. Warm late-afternoon sun falls
in long slanted shafts across the floor, with crisp violet-blue shadows; scattered papers and an overturned chair,
calm and empty, readable shapes for a shooter's interior.

## 5. A rooftop route: the Larkspur's pool terrace and the Boulevard Bridge

A view at eye height on the rooftop pool terrace of a hotel podium about fifteen metres above a city boulevard in a
futuristic capital, stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm
palette, clean graphic shapes, no text, no letters, no logos. A long rectangular turquoise pool with white loungers and
folded parasols in mustard and white; planters with clipped hedges; a waist-high glass parapet; a round landing pad
with a white painted circle and a small parked air taxi (a compact white quadrotor cabin with four ducted fans). From
the terrace a glass-walled sky bridge with a white steel frame spans across the wide boulevard below to the glass roof
of a shopping arcade on the other side. A thin steel zipline cable runs from the arcade roof down toward a river
embankment. Around and above rise sleek glass skyscrapers with setbacks, the hotel's own slim tower rising straight up
behind the terrace. Far below, the boulevard with its median trees and a neat line of abandoned small white cars. Warm
late-afternoon sun, long violet-blue shadows, a pale blue sky with a large pale moon.

## 6. Bird's-eye mood: the city centre from above

A high bird's-eye view looking down at an angle over the centre of a futuristic capital city, stylized, flat
cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm palette, clean graphic shapes, like a
hand-inked map illustration, no text, no letters, no logos. A regular grid of city blocks: a wide east-west boulevard
with a green tree median, crossed by a grand north-south civic axis that runs from a river embankment in the
foreground, past a transit hall with a glass barrel-vault roof, across a large paved square with a tall monument, to a
domed civic hall and formal gardens with a long reflecting pool. Around the square stand a cluster of tall skyscrapers
with setbacks in white, pale teal glass and one in orange glass; lower blocks of shophouses with coloured awnings;
a deck-access apartment block in a U shape around a courtyard; a multi-storey car park; a half-built concrete tower
frame with a yellow tower crane; a raised concrete light-rail viaduct running north-south with a red train and two
small stations; glass sky bridges between podium roofs. A teal river along the near edge with a small pier; a sunken
expressway in a concrete trench along the far edge. Long violet-blue shadows of the towers across the streets in warm
late-afternoon light, small abandoned cars in a neat queue, calm and empty.
