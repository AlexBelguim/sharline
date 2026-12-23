# Level 2 guns: base drawings and prompts (2026-12-23)

The step right above today's guns. `python level2_mock.py [type ...] [--sheet out.jpg]` draws `raw/level2_<type>.jpg` (about 2 s each);
`python level2_prompts.py <type ...> [--boost 1.2] [--seeds 11]` paints them on the graphics card. Nothing is painted yet, and Alex has not seen these.

**The family.** Two off-white hull shells over a dark graphite frame, with a gap between them where the frame shows. Every end, gap and cooling cut
leans the same way. One crease runs along the side. One vermilion stripe, the waterline, follows the lower edge and gets thinner toward the front;
it is paint, not light. Three slanted cooling cuts in the front shell. The same grip and shoulder pad on all long guns. No light at all.

**Below levels 3 and 4:** no open machinery, orb, ring or glow. **Ammo:** every magazine and box is closed, with no window, belt or shells in view.

- **Pistol** (today: Wren, Mastiff). A sliding white rear shell stops at a slanted gap in front of a fixed white nose; a white spine runs down the
  back of the grip. Apart from level 1: a curved grip and one body line in place of a slab slide on a block.
  Moves: slide, trigger, safety, slide catch, magazine (in the grip). Flat cover on top takes a small sight.
- **SMG** (today: Hornet). Short and high at the back, falling toward the nose; straight magazine, a hand stop under the nose, one-armed stock.
  Apart from level 1: a sloping body in place of a box, and a stock that is part of the design.
  Moves: folding stock (hinge behind the body), charging handle, ejection cover, trigger, safety, magazine and its catch.
- **Rifle** (today: Mako). Three even parts with a curved magazine and an open triangular stock. Apart from level 1: the colours are turned round
  (white body, dark grip and magazine), and the long toothed rail becomes a smooth front hull with a dark belly for the hand.
  Moves: charging handle, ejection cover, trigger, safety, magazine and its catch. Short rail for sights.
- **Shotgun** (today: Bison, Walrus). Stock and grip in one sweep, thick barrel over tube, wide mouth, a boat-shaped white pump.
  Apart from level 1: the short heat shield and the pump follow the body's lines; no wood and no side plates.
  Moves: pump, ejection cover, trigger. Loads from below; the loading gate is not visible from the side. Short rail and a red front bead.
- **Sniper** (today: Warden). The longest, thinnest front, a big scope up high, a flat rest far forward for the second hand (Alex's rule for snipers).
  Apart from level 1: a slim tapering hull in place of a rail box, and a cheek rest on two posts.
  Moves: bolt with its round knob, cheek rest (up and down), trigger, safety, magazine. The scope is a separate part on the rail.
- **Heavy** (today: Pelican). The deepest body: both hulls slope down to a dark feed cover, and a big rounded box hangs under it.
  Apart from level 1: the belt runs closed inside, and the box is shaped like the hulls.
  Moves: feed cover (hinged at the top), box, charging handle, carry handle, two-legged stand, trigger, safety.

**Watch for in the paintings:** a stripe that starts to glow, a window in a magazine, cartridges at the feed cover, extra cooling cuts,
letters on the shells. If the outline drifts, raise `--boost` to 2 (the orb SMG kept its shape at both 1.2 and 2).
