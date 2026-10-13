# Fjord range night sky

Krea2 (tools/comfy_gen.py, no LoRA), prompt and seed in assets/maps/fjord_range/src/gen_textures.py (`fj_sky`); bodies painted in by process_textures.py from art/briefs/ship_hub/planets/: [["02_planet_earthlike.jpg", 45.0, 12.0, 11.0, 0.16, 1.0], ["06_moon_range.jpg", 300.0, 30.0, 2.6, 1.0, 0.75], ["03_moon_ocean.jpg", 112.0, 38.0, 3.4, 1.0, 0.75], ["05_moon_desert.jpg", 168.0, 22.0, 3.0, 1.0, 0.8]].

Strip: 1024 x 6144, faces +X,-X,+Y,-Y,+Z,-Z (glTF / Bevy, +X east, -Z north), as assets/maps/showhome/backdrop/sky/build_sky.py. The panorama's centre (U .5) is north. The aurora is not in it: the game animates it.
