# House recovery craft

## Lisle return spindle

The Lisle uplink is a half-open porcelain cocoon. One continuous shell wraps around the diagonal flight axis. Its peeled edges taper to points on either side of the helix. The curved back has two narrow openings that let daylight through behind the crystal. The front carries the LISLE 04 stencil. The builder draws the stencil, chips, scribed joints and heat streaks. The reference image stays outside the game assets.

The builder checks that the shell closes around the lining and rim, that the optical parts stay inside the glaze and that the external fittings clear the lining. It also checks that all four shock mounts touch the shell. Run the uplink command below with `--check` in place of `--views` to check the geometry without exporting.

The 1536 by 1728 maps carry base colour, tangent normals, roughness and exposed metal. The metal keeper, rubber conduits, glass, illuminated edges and broken paving have separate finishes. A short-range occlusion bake is stored in vertex colours. Only the game copy uses outdoor luminance for the crystal and glass.

The game uses a local reflection probe, filtered from six high-quality views of the Berth 1 apron. All spindles share this static view. The camera angle changes the reflection. The time of day and moving objects in the reflection stay fixed. Hardware without local probe support relies on direct light.

The game uplink has two scenes. Scene 0 holds the 30,232 triangle porcelain assembly. Scene 1 holds the 7,711 triangle impact. The two share a heading. Only the shell takes the placement's pitch and depth. The original two solid volumes still cover the receiver. The tips and debris are visual trim. Keep the centre of the extraction zone free.

`fracture.py` clips adjacent pieces of concrete against each other, tilts them toward the break and collapses the inner corners into the socket. Each piece extends below the pavement. The shell and rock share a contact bake before export. The game adds the scorch and hairline fractures 6 mm above ordinary paving. The 14 mm Berth 01 finish covers that layer with its own painted cracks.

Check all four Harbour Front installations with `node tools/dev.mjs run --capture ../assets/maps/harbour_front/impact.ron`. The shots in `game/target/lisle-impact/` include both sides of the tip, the pier, the town and the lower eastern quay.

The [Berth 01 comparison](../../../art/mocks/harbour_views/berth_one/index.html) includes four matched views under **03 · Impact**. The additional test shots show how the same rubble sits on the [pier](../../../art/mocks/harbour_views/berth_one/sites/pier.png), in [town](../../../art/mocks/harbour_views/berth_one/sites/town.png) and on the [lower quay](../../../art/mocks/harbour_views/berth_one/sites/east.png).

## Descent pod

The 2.9 m pod has one 25,536 triangle shell and one 7,768 triangle plug hatch. The complete studio GLB opens in a closed pose. The runtime copy has two scenes sharing the 1024 square heat, normal and surface maps. Scene 0 is the capsule and scene 1 is the hatch in its hinge frame. The starboard pin sits at (0.90, -0.87, 0.52) in design coordinates and (0.87, 0.52, -0.90) in the landing frame. The shell and hatch are occluded separately.

The door turns 1.98 radians. The builder checks mesh intersections at 33 equally spaced poses and verifies exit clearance. The landed hull has collision. Door movement remains cosmetic. The legacy procedural kit geometry and its budgets are used by offline kit checks. The imported GLBs have higher triangle counts and no automatic LOD.

## Rebuild

Run from the repository root with Blender 5.2. The commands regenerate the packed Blender files, FBX, single-scene GLBs, studio views and the game copies in `game/assets/models/house`.

```powershell
$blender = 'C:/Program Files/Blender Foundation/Blender 5.2/blender.exe'
& $blender -b --factory-startup --python-exit-code 1 -P assets/props/house_pods/build_house_pods.py -- uplink --views
& $blender -b --factory-startup --python-exit-code 1 -P assets/props/house_pods/build_house_pods.py -- descent --views
```

To render a six-second turntable, run the following commands after exporting the uplink. The camera, lights and rotation exist only in the review scene.

```powershell
& $blender -b assets/props/house_pods/uplink.blend --python-exit-code 1 -P assets/props/house_pods/review_spindle.py
ffmpeg.exe -hide_banner -loglevel error -framerate 24 -start_number 0 -i game/target/lisle-turn/%03d.png -frames:v 144 -c:v libx264 -crf 16 -preset medium -pix_fmt yuv420p -movflags +faststart art/mocks/props/lisle_turn.mp4
```

To update the reflections after changing the quay, capture the six faces with the project development build, then bake the KTX2 pair.

```powershell
node tools/dev.mjs run --capture ../assets/props/house_pods/quay_light.ron
& $blender -b --factory-startup --python-exit-code 1 -P assets/props/house_pods/bake_quay.py
node tools/dev.mjs capture harbour_front --shots spindle_quay,uplink,spindle_detail,spindle_reverse --quality high --shadows high --size 1600x900 --out game/target/house-review
```
