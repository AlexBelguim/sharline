# Showhome painted sky

Model: krea2_turbo_fp8_scaled.safetensors via tools/comfy_gen.py.
Seed: 260084; steps: 8; no LoRA for text-to-image; port 8188.
Native source: 4096 x 2048; final panorama: 4096 x 2048.

Prompt:

Full spherical equirectangular panorama of only a calm painted late afternoon sky, horizontal 2 to 1 panorama. Warm pale cream peach horizon gently fading to a soft muted blue zenith. A few broad soft cumulus clouds, simple hand-painted shapes and broad very subtle brush patches, cream sun-facing edges and lavender shadow undersides, stylized game concept painting, clean low contrast colour, balanced even sky, no photographic grain. No sun disc, no land, no buildings, no birds, no aircraft, no objects, no letters, no words. Lower hemisphere is plain blue grey ground haze. The left and right ends continue the same horizon.

Processing: 192 px periodic end blend, softened zenith pole, lower hemisphere exact fog sRGB (.66,.76,.86). No sun disc.

Face order: +X,-X,+Y,-Y,+Z,-Z; glTF/Bevy Y up. +X=east,-X=west,+Y=zenith,-Y=nadir,+Z=south,-Z=north. Each face uses cube sampling vectors documented in build_sky.py. Panorama centre U=.5 is north; longitude increases toward east.

Skybox strip: 1024 x 6144 RGB PNG; reinterpret as a six-layer cube, not a 2D stretched texture. Irradiance strip: 256 x 1536, panorama-blurred before cube sampling. Suggested Skybox brightness 700 cd/m2 initially; calibrate to the game exposure.

## Vibrant copy (lighting pass, DIRECTION_LOG 32)

`sky_cube_strip_vibrant.png` is the LIGHTING STYLE VIBRANT sky (`data/lighting.ron`, sky brightness 1600); the strip
above stays the ORIGINAL one (brightness 650). It was made from that strip per texel, with no image generation:
- the original's clear-sky gradient is measured per 2-degree elevation bin (Oklab: the histogram peak of L, the median
  a, b around it; the cloud-dense band 26-36 degrees interpolated);
- a new gradient is set by what the HDR view displays (Tony McMapface, post saturation 1.15, brightness 1600, EV100
  9.7) and inverted to texels: sRGB (100,150,208) at the zenith, (114,163,214) at 50, (134,177,221) at 25,
  (152,188,225) at 10, (166,196,227) at 2 degrees, and below the horizon the VIBRANT fog's (164,194,225);
- each texel is mixed between that gradient and its own cloud by a cloud alpha, smoothstep(0.02, 0.07) of its Oklab
  distance to the original gradient (a, b weighted twice); the clouds keep their painted texels, shown 2.6 times as
  bright as at the original 650, lifted 12 % of the way to white, with 60 % less of their pink-lavender (Oklab +a)
  and 30 % less of their yellow (+b), 15 % of which goes to peach (+a), so they read cream-white, not khaki.
