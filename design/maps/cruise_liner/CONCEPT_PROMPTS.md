# Opaline Reef: concept-art prompts (Krea2)

**Status: a proposal, not rendered.** Five prompts for the local Krea2 model (`tools/comfy_gen.py`), for a later batch.
They follow `MAP.md` (the layout, the palette in section 14) and the ink-and-cel style of Harbour Yard. Every prompt
is one paragraph and carries the style line the brief asks for. Suggested size: 1536 × 864 (16:9) unless noted; try
three or four seeds each.

The ship is original: describe it, never name a real ship, line or game. Robots in the shots are STEWARD's machines,
not player frames.

## 1. Key art: the establishing shot

```
A giant futuristic cruise liner from the 2060s grounded on a coral reef at the mouth of a turquoise lagoon, seen from low over the water off her starboard bow, three-quarter view, the whole ship filling the frame from bow to stern; she lists gently toward the camera so her waterline sits deeper on the near side and the sea laps higher up her hull; opal-white superstructure with long ribbons of balconies, a sea-glass teal lower hull with a soft coral band at the waterline and a thin pale-gold stripe, a tall sculpted funnel with a coral fin and a white satellite dish, a looping coral water slide hanging out over her side from the top deck, a glass dome in the middle of the top deck, rows of safety-orange lifeboats along her side with several davits standing empty and their ropes hanging, a round green helipad on struts at the bow in front of a curved glass bridge, a thin column of pale light rising from the helipad; white surf breaking on the reef around her bow, clear shallow water showing the reef beneath, a small resort atoll with palm trees far away to the side, a huge pale ringed planet low in a clear blue sky with a few outlined clouds; stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm palette, no text, no logos, no people.
```

## 2. Bird's-eye view

```
A straight-down bird's-eye view of a long cruise liner lying grounded on a coral reef, the ship running left to right across the frame with her bow on the right resting on pale reef shallows; on her top deck from left to right: tiered stern terraces, a sun deck around a tall funnel with a coral fin, a red slide tower, a small lagoon pool, a round glass dome in the middle, a large rectangular aqua pool, a pool bar, a covered buffet roof, then a curved bridge with wings sticking out over the water on both sides and a round green helipad with a white ring on its centre at the bow; a coral water slide loops out over the lower side of the ship and back; safety-orange lifeboats in a row along both sides, some gaps where boats are missing; a small white tender boat waiting at a platform low on the near side; the water deep teal around the stern, turning turquoise and clear over the reef, with white surf lines; the ship is drawn like a clean map with readable shapes, deck planks as fine lines, shade sails as flat triangles; stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm palette, no text, no labels, no people.
```

Size: 1792 × 768 (wide), so the long ship fits.

## 3. Player's eye: the atrium

```
First-person view from the floor of a grand multi-storey atrium inside a futuristic cruise ship, looking up and across: a tall open void rising eight decks to a glass dome full of daylight, ring galleries with cream parapets and brass handrails stacked one above the other, two glass lift cars on the side walls, one stopped halfway up, a sweeping cream staircase curving up on the left, terrazzo floor in cream and gold, potted palms in brass planters, a grand piano tilted slightly askew near a kiosk, a reception desk of pale wood and brass on the right with a dark security turret mounted behind it, a huge hanging sculpture of overlapping translucent opal discs in lilac and ice blue hanging on long cables that lean slightly to one side because the ship is listing, the whole room tilted a few degrees so the horizon through the dome is not level, suitcases and a brass luggage cart abandoned on the floor, a small flying service drone hovering in the void; quiet and empty, warm interior light; stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm palette, no text, no signs with writing, no people.
```

## 4. Player's eye: the pool deck

```
First-person view standing on the teak top deck of a huge futuristic cruise ship at late morning, looking forward along the pool deck: a large aqua swimming pool in the foreground whose water surface is visibly tilted against the pool's edges because the ship is listing, the near side of the pool drained to show pale tiles and the far side overflowing onto the deck in a thin sheet of water, white sun loungers slid together in a heap against planters with palm trees and agave, cabanas with striped coral and cream awnings under an upper sun deck balcony on both sides, a pool bar of pale wood, a round glass dome pavilion behind the pool, a red slide tower behind with a coral tube slide that loops out over the ship's side against the sky, a thin zipline cable running overhead toward a mast at the front of the deck, the sea and the horizon leaning slightly beyond the railing, a pale ringed planet in the sky; two small flying drones circling the slide tower; stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm palette, no text, no logos, no people.
```

## 5. Set piece: the helipad extract under the bridge

```
A dramatic wide view of the bow of a huge listing cruise liner from above and behind the bridge, looking down over the curved glass bridge with its wings reaching out over the sea onto a round green helipad on struts below it, a safety net around the helipad's rim, a column of pale white-blue light rising from a metal receiver ring in the helipad's centre into the sky, two squat anti-piracy turrets on the helipad's back corners with their lights off, exterior steel stairs running down from the bridge wings to the helipad; a tall heavy robot in navy and white armour with gold trim, a sensor head shaped a little like an officer's peaked cap and a small funnel-like cooling stack on its back, standing on the bridge wing looking down at the pad, two sturdy four-legged robot dogs with front shield plates beside it; below the helipad the cluttered forecastle with anchor chains and winches, white surf breaking on a coral reef around the bow, turquoise shallows; tense, the moment before an extraction; stylized, flat cel-shaded colours, bold black ink outlines, bright daylight, saturated but calm palette, no text, no logos, no humans.
```

## Notes for the batch

- Krea2 tends to add writing on hulls and signs; every prompt says "no text", and the batch should reject images with
  lettering rather than paint it out.
- If the list reads as a camera tilt in shot 1, add "the ship leans, the sea stays level" or lower the angle.
- Keep the environment calmer than the players: if a render comes out candy-bright, add "muted sea-glass teal, soft
  coral" to the colour words.
