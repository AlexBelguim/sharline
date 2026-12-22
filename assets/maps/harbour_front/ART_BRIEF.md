# SHARD/LINE map art and materials brief

Upgrade **[MAP / AREA]** in the existing SHARD/LINE project. Work directly in the game and use the approved **Harbour Front, Berth 01 west quay and dispatch office** as the visual quality target. Keep your work inside the assigned area. Other agents are working in the same checkout.

## Start with the references

- Read `CLAUDE.md` and `AGENTS.md`, then `art/DIRECTION_LOG.md`, `art/STYLE_GUIDE.md`, `design/LORE.md` and the relevant map documents. Cross-check `design/systems/CAMPAIGN_LORE_BIBLE.md` against current canon. Look up the location, company names, cargo and events before writing signs or dressing rooms.
- Open `art/mocks/harbour_views/berth_one/index.html`. Compare both areas with the slider. Under `after/`, study `quay.png` for composition, `bollard.png` for close-up detail, `gate.png` and `truck.png` for industrial props, and `watch.png` and `records.png` for building identity and interior lighting.
- Inspect `assets/maps/harbour_front/berth_one.blend`, `berth_one.py` and `README.md`. The Blender source shows how the geometry and materials were made. See `game/crates/maps/harbour_front/art/src/berth.rs` for integration and `game/assets/maps/harbour_front/dressing/west_gate_light.ron` for local lights. Treat these as read-only references when assigned elsewhere.

## Match the approved style

Aim for a stylized, sunlit industrial world with believable materials. Keep broad, clean shapes, strong silhouettes and the existing painted palette. Use warm concrete, faded enamel, cool shadows, dark iron and restrained safety colours where they fit. Make materials distinguishable in shade as well as sunlight. Keep important routes, doorways, cover and player silhouettes easy to read.

Build close-up details in Blender at real scale. Give edges a small bevel where light should catch them. Model functional parts such as brackets, bolts, seals, hinges, cable runs, rope and drains. Use custom colour, normal and roughness/metallic textures. Put wear where something caused it, such as chipped corners, wheel paths, rust under fittings, damp seams and dirt at ground contact. Keep large surfaces quiet. Avoid uniform noise, excessive gloss, generic crate piles and floating details.

Give each space a job. Show who worked there, what they handled and what went wrong. Carry one or two lore details between nearby objects. At Berth 01, the freight number on the container, forklift load and reroute order connects the scene. Find an equivalent detail for your location. Keep new clues visual unless gameplay changes were requested.

## Work in small, verifiable batches

1. Check the current files and other agents’ changes. Pick one connected area and take baseline in-game captures from player height, close up and across the main sightlines. Keep those camera settings.
2. Use the existing kit and sector files where they fit. Use Blender for custom geometry and materials. Save editable source under `assets/maps/<map>/` and export the game-ready GLB under `game/assets/maps/<map>/`. Keep new dressing and lighting in an area-specific file. Preserve existing collisions, openings, loot, spawns and routes unless explicitly assigned structural changes.
3. Match light sources to visible fixtures. Check contact shadows, reflections, bright spots and dark corners in the actual game. Inspect every important object from multiple directions. Ground damage must look like broken pieces of the same surface, with convincing depth, irregular edges, exposed material and a dark contact seam. The original Berth 01 impact crater is the exception to the approved quality bar.
4. Use `node tools/dev.mjs` and the project’s build and GPU queue. Set your own `VETF_TARGET`. Run `check <map>`, test any changed crate and build between code batches. For data-only edits use live reload and captures. Follow `docs/dev/` and the Berth 01 README for the exact commands.
5. Compare the same cameras before and after each batch. Fix clipping, flicker, obvious repetition, mismatched scale and lighting issues before expanding. Show real in-game screenshots, report the checks and call out anything still untested. Leave gameplay testing to the user. Never overwrite another agent’s work or close a running playtest.
