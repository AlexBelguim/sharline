# Direction log — decisions from the user (these override concept BRIEFs)

1. **Weapons are modular.** Swappable stock, foregrip, optic, magazine. Mako upgrades: front shield, laser,
   flashlight, underbarrel grenade launcher. Warden upgrades: thermal optic, front bipod.
   Full spec: `art/WEAPON_MODULAR_SPEC.md`.
2. **Mako: `art/concepts/mako/v09.png` is THE master reference ("perfect").** It has no iron sights
   (ignore the small block behind the optic). Match v09:
   - a long, slightly squared free-float handguard with 3 rows of rounded slots, running nearly to the muzzle,
     with a full-length top rail;
   - **NO ammo counter** (user: "leave out the ammo count"). There is no "30" display and no glowing counter
     anywhere on the Mako. Its only emissive is the optic's reticle glint, which belongs to the optic;
   - a slotted birdcage-style flash hider (stylized), not an angular compensator;
   - graphite receiver;
   - **bone** angular collapsible stock, pistol grip and magazine (the mag has a long vertical window slot);
   - the default optic `optic_holo` is a **bone-coloured** box holo sight with an ice reticle glint.
   v04/v02 are secondary references for the straight side profile.
3. **Kestrel's face/eyepiece: use `art/concepts/kestrel/v06.png`.** Her LEFT eye stays visible:
   the eyepiece is a small **translucent teal hexagonal lens** (glowing teal rim, see-through tinted glass,
   the eye clearly visible behind it). It is held by a thin dark strap running around the head
   to a compact earpiece on her left ear. It is NOT an opaque visor and must not cover the brow or cheek.
   Also from v06: blue-black asymmetric bob with teal-dyed ends (long on her right side), tall charcoal collar
   with teal piping, bone chest plate with dark straps, and a calm, determined expression.
   Her chest plate is outfit styling only (no tier pips), see item 5.
4. **Varga is dropped.** The heavy breacher archetype read too bulky and male-coded. The second agent is now
   **SOLACE**, a field medic / healer support with a more typical, graceful female hero-shooter design.
   Her brief is `art/concepts/solace/BRIEF.md`; the old `art/concepts/varga/` folder is archived and must not be used.
5. **Armor becomes energy shields that any agent can wear.** It is not part of any character's design.
   A universal **shield core** module sits at the same socket on every agent. The tier (T1 white, T2 blue,
   T3 violet, T4 gold) shows in the colour of the hex-shard particles when the shield is hit or cracks.
   A recon skill (Kestrel's eyepiece scan) can read an enemy's tier from long range.
   Details are in `art/STYLE_GUIDE.md`, "Shields instead of armor plates".
6. **Shield = halo above the head** (supersedes the back-mounted shield core in item 5). The halo's colour,
   lit arcs (coverage zones), ring shape (core type) and orbiting power cells (drain / power level) encode
   the armor's stats. Full spec: `art/HALO_SHIELD_SPEC.md`. Characters need a `<P>_SOCKET_Halo` empty.
7. **The halo is dim when idle but never hides how heavy someone is.** As with gear in EFT, anyone can always
   read the **weight class** (Light / Medium / Heavy) from the halo's size, outer weight band and power-cell
   count, plus the dimmed tier colour. Coverage arcs, pips and shards flare up on hit. Exact stats only show
   up through a scan. See "Readability layers" in `art/HALO_SHIELD_SPEC.md`.
8. **No ammo counters on ANY weapon (genre rule).** Not knowing exactly how many rounds you have left, and
   checking or topping off magazines yourself, is part of the extraction-shooter feel. The Warden loses its
   receiver counter too, so neither gun has a glowing ammo display. Base guns may then have **no emissive at
   all**; only optics carry a small reticle/status glow. Magazine **window slots** (like on the Mako v09
   mag) stay. They are physical, approximate, and useful for a mag-check animation. Model a few visible
   cartridges behind the window so a mag check can show roughly how full it is.
9. **Per-arc armor tiers and ammo × tier** (decided with the game session; details in `game/DESIGN_DELTAS.md`).
   Every halo arc (head / torso / arms / legs) has its own tier, colour and shield pool. Weight class = sum of the
   arc tiers. Ammo is chosen per loadout as a type (Standard / AP / Shrapnel / RIP / Slug) and a tier (I–III), and
   halo penetration depends on weapon class × type × tier.
10. **Map themes chosen.** TDM map = **A "Showhome"**: near-future 3D-printed show homes in a half-built suburb,
    with a delivery truck in the street and a construction crane (`design/maps/tdm/concepts/_candidates/A_showhome_*`).
    Gun range / hub "The Yard" = **B: Nordic fjord** setting, with the HQ facility by a fjord, snowy mountains,
    cool light, and the long range running toward a tunnel in the cliff (`design/maps/range/concepts/themeB_*`).
11. **TRELLIS is for placeholders only. NEVER use TRELLIS (or any image-to-3D) for maps.** The current TRELLIS
    characters (Kestrel, Solace) are stand-ins. They don't look polished, so they get remade properly once the game
    works. Maps are built procedurally in Blender as a modular kit, textured with Krea2-made stylized textures, and must
    look like the concept art (Showhome = `design/maps/tdm/concepts/_candidates/A_showhome_*`).
12. **Optic rules.** 1x sights (red dot, holo, projector) are looked THROUGH in 3D, so they need a large clear
    aperture: front and rear windows about the same size, thin frames, no tunnel. Magnified optics (3x, 6/12x, thermal)
    switch to a scope view in code, so their lens size is cosmetic. 1x sights keep a slight ADS zoom (red dot 1.15,
    holo 1.25, projector about 1.2; values in `game/assets/data/attachments.ron`).
    **New high-end optic `optic_projector`** (Valorant-style): a low-profile housing whose flaps fold open on ADS and
    project a holographic reticle frame in mid-air, with no glass. Game side: flap animation on ADS, hologram above
    about 80% ADS, a data entry in attachments.ron.
13. **Warden follows `art/concepts/warden/concept_main.png` proportions.** The user found the first build bulky and
    stumpy: slim handguard over a separate lower, more exposed fluted barrel, smaller mag, slim skeleton stock.
14. **First launch asks for a player name** ("callsign"). It is saved to the profile and editable later. `--name` still
    overrides it for automated runs.
15. **Hosting always goes through a lobby, which is its OWN FULL SCREEN** (mockup `design/ui/mockups/png/06_lobby.png`, not a popup). Players join the lobby first; the host picks map and game mode (plus
    score and time limit) there and starts the match. Today: TDM on Showhome plus the gun range. More modes and maps
    plug into the same selectors later.
16. **Playtest round 1 (2026-10-08): run-and-gun feel.**
    - **Movement:**
      - Sprint is the default and holding Shift walks.
      - A slide starts from a normal run, not only from a full sprint.
    - **Aiming:**
      - Aiming never slows movement and works in every movement state (sprint, slide, air, jetpack, zipline).
      - Aimed shots are accurate in every state. Hip fire keeps its movement penalties.
      - Shooting while sprinting is allowed.
      - Aiming down sights is much faster.
    - **Guns:**
      - Recoil is much stronger, the AR's most of all. Recoil control is the skill check.
      - The AR's time to kill is lower.
      - The SMG is weak at range.
    - **Feel:**
      - A slight camera wobble while sprinting and shooting.
      - The gun sways a little.
      - Tracers are more visible.
      - Hit markers and shield cracks show on the player that was hit, not at the crosshair.
      - The default crosshair is a small cross.
      - An empty gun clicks when you pull the trigger.
    - **Modes:** a free-for-all deathmatch mode next to TDM.
    - **Keys:** Heal defaults to B, and fire mode moves to H.
17. **Playtest round 2 (2026-10-08): gunplay and a simpler loadout.**
    - **Recoil:**
      - Standing still, every gun has a fixed recoil pattern with no randomness, so it can be learned.
      - Moving adds random bloom on top of that pattern, Apex-style. Moving is never more accurate than standing still.
      - Aimed shots stay accurate while moving (item 16): aimed bloom is small, hip fire takes most of it.
    - **TDM and FFA loadout:**
      - There is no LOADOUT button on the start screen for now.
      - There is no agent pick, because these modes have no abilities. The jetpack stays.
      - Armor is ONE tier pick (T1-T4). A tier is a fixed combination of the existing per-arc tiers (no new armor):
        T1 = 1/1/1/1 (head/torso/arms/legs, Light), T2 = 2/2/2/2 (Medium), T3 = 3/3/1/1 (Medium), T4 = 4/4/3/2
        (Heavy, the best combination the loadout allows). There is only one halo, so no halo pick.
      - Everyone carries 6 magazines of the magazine type they pick, all loaded with the one ammo type they pick.
      - Point costs and the point total are reset so the choice is a trade-off: T4 armor plus the best ammo does
        not fit.
    - **Agents in TDM and FFA:** once the agent models are done, every player gets a random agent at the start of
      the match (there is no pick).
    - **Telling friend from foe:** in team modes, teammates get a soft glow. Enemies get NO glow and no colour tell.
      The way teammates are identified must carry over unchanged into the extraction mode (squad members glow,
      everyone else looks plain).
    - **Grass:** the lawn needs a new look. The hedges and the bullet holes are kept.
    - **Performance:** 270 fps (4K borderless, HIGH) should be higher. Look for what holds the frame rate back.
18. **Playtest round 3 (2026-10-08).**
    - **Warden:** hip fire gets a penalty even standing still. It is not random: the barrel drifts on a fixed sway that
      the crosshair shows.
    - **AR recoil:** a T shape. It climbs straight up first, then swings left and right across the top.
    - **Attachments:** stocks lower vertical recoil only; front grips lower horizontal recoil only.
    - **Loadout:**
      - A NO HALO armor option for 0 points.
      - The MAG attachment is the magazine pick (you always carry 6), with no separate magazine row.
      - Every pick shows its point cost at all times, and the total is always visible.
    - **Bullet marks:** none on lawns.
    - **Slide:** faster and longer.
    - **Clipping:** fix seeing into walls while sliding, and getting stuck in the zipline pylon at the end of a ride.
    - **Laser:** draws a visible beam, within 25 m.
    - **AR damage falloff is gentler:** no sudden extra hit around 45 m (proposal: 46 to 35 m, 42 at 60 m, 38 at 90 m).
    - **Bullet penetration:** glass, fences and thin bushes/hedges let bullets through, with a small damage loss. Walls,
      concrete and vehicles stay solid. Guns stay hitscan. Penetration depends on how much material the bullet
      crosses, so the corner of a thick bush can be shot through while its middle stops bullets. Bullet holes in
      glass and thin materials are see-through where possible.
    - **Physical materials:** every surface has a material id (glass, wood, sheet metal, foliage, concrete, ...). It
      is authored in Blender on the art materials and on convex `COL_` collision volumes, then exported as
      `collision.json`. The game builds collision from it and measures thickness itself. Spec:
      `art/briefs/MAP_MATERIALS_SPEC.md`. The remade map follows it.
      Bullets go through interior drywall with a big damage loss; house outer walls stop them. AP rounds lose less
      damage through materials.
    - **Loot containers** (for extraction): many kinds of container, each a reusable prop with type ids:
      backpacks, duffels, weapon and ammo boxes, metal crates, toolboxes, cabinets, PC cases, electrical boxes,
      safes, barrels, hidden stashes. **Lootable means slightly open** (a door ajar, a drawer out, a lid
      cracked); decor stays closed. Brief: `art/briefs/showhome_rebuild/03_LOOT_CONTAINERS.md`.
    - **Props** go into a reusable library shared by all maps. Free CC0/CC-BY models are allowed when they are
      restyled to our look. Fences are open and thin. Each boundary between surfaces gets one edge treatment.
    - **Build mode:** an in-game editor. The modelling agent builds the fixed kit and the main props as instances.
      The user moves, deletes and adds library props and sets every loot spot, spawn, extract and invisible wall,
      saved in `placements.ron`, which the agent never overwrites. Brief:
      `art/briefs/showhome_rebuild/02_BUILD_MODE.md`. It comes before the map rebuild.
    - **Death screen:** a death cam that turns to show where you were shot from (no replay of the fight), a LOADOUT
      button, a RESPAWN button with the countdown, and a recap of damage taken and given, per zone, for that life.
    - **Applying loadout changes:**
      - From the death screen there is no CONFIRM: the RESPAWN button applies the changes.
      - While alive, CONFIRM works, and Esc applies the changes too when they are within the points.
    - **Test bot for solo testing:** a host-side bot that stands still and aims at your head when it sees you. The
      host gets ADD BOT / REMOVE BOT in the lobby, plus `--bots N` on the command line.
    - **Variable scopes:**
      - The Warden's scope zooms smoothly from 6x to 12x with the scroll wheel.
      - A NEW, more expensive 1x-3x variable optic next to the fixed 3x, which stays.
      - The zoom is remembered per player and per optic.
      - Both reticles are a thin line cross.
    - **Recoil tune after testing:**
      - The Mako's T has a 15-round stem, about 70 % more total climb over a 30-round mag, and a 60 % wider bar.
      - The recoil reset is gradual: the pattern rewinds step by step after a pause, and a slow tap is always the
        first bullet.
    - **Air control:** you can steer sideways in the air. Strafe jumping is allowed up to 9 m/s, and past that you
      only turn.
    - **Mag check:**
      - Pressing the key tilts the gun so you see the magazine and shows the estimate popup.
      - The magazine window shows a coarse fill level that you cannot count.
    - **Bots** give up their seat automatically when a real player joins.
    - **Loadout screen:** shows the real gun model with its selected attachments, and you can drag to rotate it.
    - **The SMG (Skink) is removed for now.** Its data stays so it can come back.
    - **Death recap v2:**
      - It covers your own life only.
      - It shows kill icons (headshot or body) and "your last fight": the players you damaged in the last 5 s
        but did not kill, as silhouettes with your total damage and shield damage. It never shows their remaining
        health.
      - There are no per-body-part columns.
      - The Tab scoreboard shows assists and KDA.
    - **Kill streaks** (TDM/FFA):
      - Milestones appear in the kill feed.
      - A map-wide banner and stinger play at 5; a voice line follows later.
      - A golden ember aura shows from 5 (not the ally glow).
      - The streak count sits left of health.
      - At 3 you get full health and shield; at 5 your magazines refill. A grenade reward comes later.
    - **Smoke and molotovs:**
      - Throwables that use the painted card look of the hedges.
      - Bullets carve a see-through tunnel through smoke for a moment.
      - Smoke puts out molotov fire.
    - **Exact ammo option** (an exception to "no exact ammo counters"): in TDM, FFA and the range, a setting (off by
      default) shows a permanent exact ammo counter on the HUD (and in the mag-check popup). In TDM/FFA it is a host
      match setting.
    - **Assists:**
      - The kill feed shows "KILLER + HELPER".
      - The helper gets a small ASSIST popup with a sound; a voice line comes later.
      - Deaths by fall, fire or (later) bleeding still give assists.
    - **One player model for now: Solace** (from the user's AI-generated model, with the hip drone removed). Kestrel
      is parked. **Agents as separate characters are dropped for now.** Everyone uses the same model, and abilities can
      differ later as a loadout choice. Her robe and accents come in several colours (team or cosmetic variants).
      Krea2 and Qwen Image may be used for her textures and depth.
    - **Character system:** a test session after the current queue decides between a MODULAR system (base body plus
      clothing and hair parts, colour masks, an editor, cosmetics later sold as items) and WHOLE-BODY SKINS (AI models
      like Solace on one shared skeleton). The test: the Rain base in our style, rigged, one fitted outfit, two
      hairstyles and a helmet, next to Solace.
    - **Streak extras, free-for-all only:**
      - From a 5 streak, each kill adds +5 % movement speed, up to a cap.
      - The streaker is revealed to everyone through walls (a name marker with a bounty icon). This is a deliberate
        bounty exception to "no enemy tells".
      - After 10, the announcement repeats every 5 kills.
    - **Laser:** V turns it on and off. Your own dot stays visible while scoped. When the gun is lowered or busy
      (sprint, reload, heal, ...), the beam follows the barrel.
    - **Planned modes:**
      - Low-gravity snipers: Warden only, no armor, no loadout, one shot kills.
      - Grenade launcher only: no jetpack, faster movement.
19. **Map polish, Showhome v3 (2026-10-11).**
    - **The world is abandoned.** Everything in the game is abandoned: dressing, props and textures should say so.
      Examples: cars left with open boots and doors, scattered belongings, overgrown edges, dust and stains. Keep it
      stylized, not photoreal grime.
    - **Showhome v3 must feel like a finished, heavily contested extraction POI.** It must tie together as one place.
      The order of work:
      1. The showroom core: the four homes and their gardens.
      2. The three houses on the other side.
      3. Then the worksite, including the basement parking (the worst offender).
    - **Houses:**
      - Clean seams where the attached houses meet.
      - Real interiors: a living room and a kitchen, with walls placed so the stairs make sense.
      - Exteriors fully finished: right window sizes and placement, right door placement, upper-floor panels lined
        up.
      - The opposite pair gets a different front: for example, a wood element.
    - **Grounds:**
      - Kerbs and ground transitions like the original Showhome.
      - Hedges with no gaps.
      - Wood with variety and real depth.
      - A proper shed and greenhouse. Greenhouses must not be walk-through.
      - Gardens that differ from each other (a BBQ and other garden life).
      - Road markings; textures with character.
      - No bookcases in front of windows.
      - No path cutting between each garden.
    - **Worksite fencing:**
      - Mesh fence panels standing in concrete blocks, linked panel by panel, not one continuous fence.
      - Blue tarp screening on parts of it.
      - Concrete and dirt with variety.
    - **Props:** a TRELLIS placeholder is fine when a prop is needed fast (not for architecture).
20. **Player model: Rain (2026-10-11).** Player-model modelling is skipped for now. Every player and bot is Blender Studio's
    Rain, unedited in looks (CC BY 4.0, credited), animated with Quaternius's Universal Animation Library (CC0). This
    replaces the "one player model: Solace" decision in item 18; Solace and Kestrel stay parked.
21. **Raid size and the prop quality bar (2026-10-11).**
    - **Extraction raids hold 16 players.** All eight spawn zones are used, so S7 and S8 are always open
      (`design/maps/extraction/LAYOUT.md`, section 6).
    - **Bullet penetration is wanted.** It is queued after the weapon-slots work.
    - **The prop quality bar is the second-pass rebuild** (`art/props_audit/before_after/`, 2026-10-11): real parts with
      depth (doors, drawers, shelves, slats), the v3 palette and textures, and abandoned touches. The user: "those props
      seem like the quality I want". Houses, poles, pylons and every other v3 asset should match it.
    - **More props wanted:**
      - several furniture sets for houses (kitchens and kitchen cabinets, bedrooms, lighting fixtures);
      - more playground equipment;
      - raised garden beds;
      - the rose bushes and frames the user liked on the original Showhome;
      - the loot boxes (ammo, weapon, tool chests) at this bar;
      - vehicles: normal cars, a pickup, a semi, and a cement mixer.
22. **Friends, a custom launcher, and a spaceship hub (2026-10-11).**
    - **Friends in game:** a permanent player ID, friend codes, adding players from recent matches, online/in-lobby/
      in-match status, and one-click Join and Invite (no more pasted invite links). Reachable from the menu, the ESC
      menu and the lobby. A local **profile** stands in for "register" (no passwords or server for now). **Match
      history** is saved per player.
    - **Custom launcher (a separate small app), peer to peer:**
      - The user has the **publisher** version: build, version, sign and push a release from their PC.
      - Friends have the **player** version: it pulls updates from the user or from any friend whose launcher is
        open, then starts the game.
      - Every release is signed with the user's private key, which never leaves the user's PC. Launchers refuse unsigned
        builds.
    - **The hub becomes a spaceship** (the old agent-select hub no longer fits, now that every player is Rain):
      - a cockpit looking out at a big Earth-like planet with moons (Earth-like, icy, desert) in a twin-sun system;
      - Rain "visits a planet" for each mode or map;
      - a resting space now, with room kept for the hideout later (workbench, farms).
      Concept art comes first.
23. **The ship hub (2026-10-11).**
    - **Style A, "lived-in explorer":** warm wood, fabric and plants over metal, in the game palette. No mix with
      the other directions.
    - **Menus are stations in the ship**, with no flat overlay. The user: "a bit like Helldivers 2" (the
      interaction pattern only; nothing copied). You walk the ship and interact with a station:
      - sit in the pilot seat for the flight console and star map (play: planet, mode, lobby);
      - the comms console for friends;
      - the ship's log for match history;
      - the locker for loadout.
      Players can walk to the stations but are never forced to. **ESC anywhere opens the same console menu** you get
      in the pilot seat, with a navbar between its sections (PLAY, LOADOUT, FRIENDS, HISTORY, SETTINGS, QUIT).
      A station opens that console on its own tab. There is one console UI with two ways in, and no separate flat overlay.
      **The game opens looking out of the cockpit window** (first person at the canopy, the planet in view).
    - **Sky:** a big white main sun with a small orange companion. An invented Earth-like planet (not real Earth)
      and moons: Earth-like, ice, desert.
    - **Gun range:** the full range is on its own moon. The cargo hold keeps one improvised target lane between
      the crates.
    - **Exterior:** concept 02, a tug body with a greenhouse strip and the drop pod under the belly, with 01's bubble canopy.
      No gun barrels: it is a home, not a gunship.
    - **Where modes are played:** extraction on the big planet, Showhome TDM/FFA on the ocean moon, the range on the
      range moon. The ice and desert moons are kept for new maps.
    - **Friends in your lobby appear in your ship, walking around.** A 3-4 s drop-pod launch starts each match
      and hides the map load.
    - **Vehicles:** the everyday car is the compact 2060s EV crossover (reference B), with body-colour variants.
24. **Robot player frames (2026-10-11).** Human player models were too hard to model, so players become **fully
    mechanical robots** (no cyborgs). The body is rigid parts on the same skeleton, so the current animations still work.
    - **Look:** screen faces with simple glyph expressions are welcome, and some frames should look friendly. A hover
      frame with no legs is being explored. It is built to hover from the start (not a legless humanoid), may be smaller
      than the other frames, and is balanced with **less HP** instead of a matching hitbox. It moves like everyone else
      and is as loud as footsteps.
    - **Frames instead of agents:** you pick a body, and each frame has its own passive and ultimate. Frames are not
      fixed role classes. New ones are added whenever there is a good idea for a gimmick. The first idea is a frame
      with a rear-facing camera that gives a rear-view-mirror view.
    - **Halo:** the halo stays as the armour indicator for now. Bolt-on plates would need modelling per frame.
      Concept art leaves the halo out; the game adds it.
    - **Chosen designs so far:**
      - **kept as designed: A (android), F1 (friendly screen face), H2 (hover) and C3 (work-frame);**
      - **F2 and R get new body plans,** because they looked too similar to the others;
      - the hover frame is H2: an egg core with a tapered thruster;
      - the work-frame is C3: slate with safety yellow and a caged twin-lamp head;
      - the rear-view frame (R) keeps a big teal-ringed rear camera on the upper back.
      Concepts are in `art/briefs/player_robots/`.
    - **Build rules (user, 2026-10-11):**
      - Legged frames are about **1.70 m**, matching today's hitboxes.
      - **Five-finger rigid hands**, on the same finger bones and grip poses.
      - **Upgrades may add bulk** visually, but hitboxes stay the same per frame.
      - **Head props can be any height; the halo is raised per prop** so it sits above the hat.
      - The rigid robots are built on Rain's existing skeleton, starting with frame A (android) as the base.
    - **Picks (user, evening):** **F2 = F2a (stocky)** and **R = R6 (V-frame)**. Modelling starts with **R6 and C3**
      (user: "start with r6 and c3"), not A. R6 is the REARVIEW frame's body; C3 gets a WORKFRAME frame.
    - Guns and armour stay separate equipment any frame can use. All designs are original; the reference robots
      from other games and films are mood only.

25. **Ship exterior and cutscenes; the showhome surroundings (2026-10-11, evening).**
    - **Ship exterior:** keep it as built. The user: "its fine we can use the concept art and h3 to make the needed
      cutscenes right no need for the outside to match the inside". Outside shots of the ship can be made as video from the
      concept art with the local MiniMax H3 model (turbo LoRAs only), and they don't have to match the walkable interior.
    - **Cul-de-sac:** none of options A, B or C. The user: "noneof them make sense to me should be the same kinda estates
      like we have already right? and do we need that much road going one?". The area around the showhome should continue
      the same kind of estate that's already there, with much less road.
    - **The new homes there are all closed for now** (facades only; interiors later).

26. **Extraction map fill and the full Wervik map: the user's answers (2026-10-11, evening).**
    - **Extraction fill** (`art/briefs/extraction_fill/PLAN.md`):
      - build **all eight zones**: 1 bridge checkpoint, 2 Line Farm, 3 Dike Farm, 4 embankment camp, 5 market garden,
        6 switching station, 7 logging camp, 8 bus stop lay-by;
      - build the **whole field cover pass** (M1-M13);
      - the defaults stand: L1-L2 loot at the new spots, keep the one long scoped lane (container deck to the road
        bridge), order the new props (beehives, tractor with bale trailer, wrapped bales, caravan, pollard willow), and only
        three new high spots;
      - **Showhome surroundings: V2, the south row** (user's pick from the redo, `estate_V2.jpg`). The estate continues
        with 7 closed copies of the extension's street home in a compact row across the south, facing a footpath and a
        green by the Old Road. One 154 m road link runs from the street's east end to the Old Road at the bus stop. The
        ring road, its stubs and the black far-field pad go. The mixer truck X2 moves about 50 m to the street's west end,
        and the old West Gate road becomes a tree-lined footpath.
    - **Full Wervik** (`art/briefs/wervik_full/PLAN.md`):
      - **Scale:** none of the offered options. The user: "corp the top the old cemetary and so should not be in it,
        liek the top of the new could be the edge from there a good road too the trainstation". Crop the top: the old
        cemetery is out, the edge runs along the top of the new one, and from there along a good road to the station.
      - **Hot zone:** the three squares together (Sint-Maartensplein, Steenakker, Vrijdagmarkt) are "the market".
      - **Bridge:** a Border Post extract at the French end only, with no invented lock walkway.
      - **Church:** one interior stair up to a belfry at about 30 m, the only high nest, with no loot there.
      - **Extracts:** always-open ones at the far ends; tune after playtests.
      - **River:** no swimming; quay ladders about every 120 m.
      - **Names:** **English only**, like the extraction map.
      - **Defaults:** real north; the French bank visible but out of bounds apart from the Border Post; a TDM/FFA arena
        around the town hall and the Vrijdagmarkt later.
      - **Boundary (user, after the redraw):** the real town at **1:1 with no cuts** (1.55 km², 2.4 km long). The old
        cemetery (Komenstraat) is out. The edge runs from the top of the new Parkbegraafplaats along Hansbekestraat and
        the through roads (Komenstraat, the Lege Kruise roundabout, Duivenstraat, Steenakker, Molenstraat) to the
        station, then along the railway. The chapel block on Steenakker's north side stays in. The 6-7 minute far-end
        extract runs stand for the first playtest; if they are too long, move the extracts in before cutting town.
      - **Phase B starts with the centre:** the three squares, the church, the town hall and the bridge with the Border
        Post, as a playable slice, then outward.

27. **The 3D ship hub is on hold; the old 2D menus come back (2026-10-11, night).** After playtesting, the user said: "the
    hub menu's dont work and the skybox should be from the art, also the vibe doenst really fit the robot astetics can
    we disable the 3d hub right now and just fix the screens the olds ones i think still look better".
    - The 3D hub is switched off by default (`hub.ron` `enabled: false`), and its code stays behind the switch.
    - The old 2D menu screens are the default again: main menu, HOST GAME, JOIN, lobby, loading, loadout, settings,
      comms. They keep the newer pieces: maps from the registry, the FRAME row, friends and history.
    - **If the hub comes back:** its sky should come from the concept art (a painted skybox), not the procedural
      shader, and its look should be rethought to fit the robot players.

28. **A redesign of the 2D menus (2026-10-11, night).** The user: "we should update the hub right withthe new theme and
    styling, frame selection in loadout and new better design", and "like with tumbnaisl for the map etc".
    - The 2D menus get a new theme that fits the robot look.
    - HOST GAME gets visual map cards with thumbnails, and the same kind of cards for modes and frames.
    - LOADOUT gets a proper frame picker that shows the robot bodies.
    - Mockups come first; the user picks a direction before anything is built.

29. **Loadout as an inventory, gun presets, lore and scrap robots (2026-10-11, night).**
    - **Loadout:** "should be like not that much be abut the selection like this", with two reference screenshots of
      extraction-shooter inventory screens. They are mood only and are not to be copied. The loadout becomes a gear
      and inventory screen: equipment slots, a backpack grid, quick use, a safe pocket and the stash. It needs "a way
      to go to the gun edits and ways to save gun pressets". It is designed first, then built.
    - **Lore** (`design/LORE.md`):
      - The player is a mind from a far more advanced civilisation, working robot frames through a link from the ship.
        The first planet is at about 2060-level technology.
      - On death the link beams the mind back up. The link's bandwidth carries the mind plus a few items, which
        explains the safe pocket.
      - The ship gets an uplink antenna and a frame constructor machine.
    - **Free runs:** a copy of the mind (it doesn't know it's a copy, and its memories are partly erased) runs a
      salvaged scrap robot. Whether the robot comes back whole, in part or not at all is still open (the proposal is in
      part, as frame parts).
    - **Scrap robots:** "design a few of these scrap robots, should like really rusty and maybe half broken mabye some
      lsot a leg or arm that have some gameplay gimick".

30. **Inventory and scrap robots: the user's answers (2026-10-12).**
    - **Inventory** (`design/systems/INVENTORY.md`, `art/briefs/inventory/`), all as recommended:
      - **Layout:** INVENTORY replaces LOADOUT. The frame and its ports are on the left, each gun with EDIT and PRESET;
        what you carry is in the middle; the stash, a container or the armory is on the right.
      - **Quick use is the rig:** its pouches are the reload wheel, its MED ring the heal ring and its THROW ring the
        throwable wheel. There are no number-key slots.
      - **Rules:**
        - magazines show only the estimate; loose rounds are exact in the stash and rough in a raid;
        - the link pocket grows from 1x2 to 3x3 with extracts and holds no guns, halos, rigs or bags;
        - the stash is 10x40, growing to 10x80, plus a starter stash;
        - containers reveal their items with a short scan;
        - parts fit in a raid by drag (1 s each); the full GUN EDIT screen is only outside a raid;
        - there is no carry weight for now.
      - **Free runs:** a random scrap kit. Extracting brings the loot plus 1-3 salvaged frame parts, and the scrap
        robot's link pocket is one size bigger.
    - **Scrap robots** (`art/briefs/player_robots/_S_scrap*.jpg`):
      - **SC2 claw is built first.** Its crane-claw left arm gives a fast, long, heavy melee swipe and pries crates
        faster; the cost is one-handed guns only.
      - **The hitboxes match the shapes:** SC2's arm box grows to the claw, SC5's to its plate, and SC3 gets a squat
        profile when they are built.

31. **Underground light and a vibrant-style texture pass (2026-10-12).**
    - **Underground:** "the underground still feel lit by sunlight it should be drker right". The worksite basement and
      parking (and every underground or roofed space) must not get direct sun: dark, lit by its own lamps.
    - **Texture style:** "alot of the textures dont really fit the game style, like non of the wervik test, and some of
      the worksite and garbage, and waterplant, the showroom is great, but look at the concept art it is highly
      saturated and colorfull like more cartoon style right, should be vibrand like the playground and the showroom".
      - **The reference is the Showhome (v3) materials, the playground props and the concept art:** saturated,
        colourful, cartoon-leaning, clean.
      - **To bring in line:** every Wervik texture, parts of the worksite, the container park ("garbage") and the
        water treatment plant.
      - **The user, later:** "dont delete any texure lets just switch them and make sure we can switch back". The vibrant
        set is a separate copy, the originals stay, and a TEXTURE STYLE switch (VIBRANT / ORIGINAL) flips between them.
      - **Also the whole extraction map** (terrain, fields, roads, farms, sites). "Showroom is fine". The style is "a
        colourful land, a little futuristic", fitting the concept art: saturated greens and golden fields, clean surfaces,
        bright accents on man-made things, and a subtle 2060s touch (not sci-fi chrome).

32. **Lighting pass, decals on the viewmodel, smoke and gas (2026-10-13).**
    - **Lighting:** "yes do the lighting pass". After the texture pass, the haze and flat light are what keep the maps
      from the concept art. Tune toward it: a strong warm sun, deeper but not black shadows, a clear blue sky, less grey
      fog. Switchable the same way as TEXTURE STYLE, with the current look kept as ORIGINAL.
    - **Decals:** "when i move to close they look like they show/render on my gun and arms" (the garage decals). Map
      decals must never draw on the first-person gun or arms.
    - **Smoke:** "the smokes should look more dense". A smoke grenade must be a solid wall of cover.
    - **Gas:** "the gas less dense should not be used as a smoke". The gas cloud is a thin, see-through haze: it hurts,
      but players can see through it, so it does not work as a smoke.
    - **Trees (later the same day):** "i think this the animation between the quality version versins because this
      also happens when am i close, also i still think thes trees look way to thin for their length". Mid-distance
      trees drew as blue, dithered ghosts. The switches between tree quality levels must be hard to notice. The trunks
      must be clearly thicker for their height: stockier and cartoon-leaning.
      On the thick-trunked broadleaf: "liek those looke way better, not all of them should have crowns at eye livel
      though otherwise the forests become to safe". Thicker trunks everywhere, but most trees keep their crowns above
      head height so forests stay open at eye level; only a few have crowns down at eye level.

33. **Robot materials, a Showhome performance pass, Wervik's 7 fps (2026-10-13).**
    - **Robots:** "yes do the robot". Apply the in-world material tweak to the player robots: lighter paint (about 1.5x
      linear), ambient occlusion baked only once, gunmetal metallic capped at 0.45, emissive 4 → 2.5, softer painted edges.
    - **Wervik:** the 7 fps was ComfyUI holding the VRAM, not the map. Its performance pass is not urgent.
    - **Showhome performance:** "we could maybe try to optimize the showroom small map, and show both the unoptimized and
      optimized in game, because this on is close to done". The user runs 270–320 fps on Showhome and close to 500 in
      Valorant. Make an optimized Showhome v3 (TDM map) that looks the same, and keep the original next to it in HOST
      GAME, so the user can compare the two in game.

34. **SCRAP CLAW becomes melee only, fast, with an energy meter (2026-10-13).** Asked whether SC2 should keep its
    pistol (its thin right arm hides under the bucket head) or go melee only, the user: "melee only, maybe we make it a
    faster bot, but it fast mode has a energy that they can use and the need to wait to refile like how mana works in
    lol but fast, because we could make it like genji give a moment it has more speed, and maybe make it so i can swig
    it claw in front of him to block bullets, but should not be constanly you know, this is a free frame, later on we
    could disable these abilties and just make it more tanky for a zombie wave shooter mode".
    - **Melee only:** no guns. The claw is its weapon.
    - **Faster** than the other frames.
    - **Energy:** a meter it spends and that refills on its own, quickly, after a short wait (like mana, but fast).
    - **Speed burst:** spend energy for a moment of extra speed (Genji-like).
    - **Claw guard:** swing the claw up in front to block bullets, paid with energy, so it can't be held up all the time.
    - **Later:** a zombie wave mode may switch these abilities off and make the claw tankier instead, so the abilities
      must be switchable in data.

35. **A new gun range on a frozen moon: the fjord range at polar night, range modes, later the tutorial (2026-10-13).**
    The user: "should we in the mean time also build the gun range map, like the fjord concept art can be on one of the
    frozen moons lets keep it dark like how areas neer the pools are half the year, and show the plannet and some moons
    in the skybox like the concept art of that".
    - **Setting:** the Nordic fjord range concept (item 10, `design/maps/range/concepts/themeB_*`): the HQ facility by
      the fjord, cliffs, the long range toward a tunnel in the cliff, the course by the water. It moves to the **ice
      moon** and is **dark: polar night**, lit by the facility, its holo signs and the sky.
    - **Sky:** the big planet and some moons in the sky, like `art/briefs/ship_hub/planets/01_sky_view.jpg` and the
      body art beside it.
    - **Look:** vibrant but in line with the fjord concept, and "more futuristic": the scoreboard can be a hologram.
      Textures made with Krea2 in ComfyUI ("use comfy again").
    - **Modes:** "strafing bots, just standing still bots, maybe choose how far they can spawn, a mode for asualt riffel
      and a mode for snipers"; one mode "like the gun range in valo just randomly spanwing bots that are only one shot
      kill with headshot and should have a scoreing board and how many bots are left in this round"; "the smaller
      ranges can maybe have more aimlab like shooting experinces"; "a place to test the nades".
    - **Tutorial:** "this should be able to be used as the tutorial map, maybe create the tutoorail after map is done".

36. **The fjord range: the user's answers (2026-10-13).** From the phase 1 plan (`design/maps/range/FJORD_RANGE.md`,
    `art/briefs/fjord_range/contact_sheet.jpg`, `design/maps/range/diagrams/fjord_layout.png`):
    - **Darkness: deep polar night** (image 09), not the planet-lit default. The base's own lights, the holo strips and
      the sky carry the scene; targets must still read at every range.
    - **Aurora: yes, animated from the start.**
    - **Sniper lane:** the 300 m open field plus a lit tunnel in the cliff with 400 and 500 m lines.
    - **Random-spawn arena:** 46 × 60 m, bots at 8–56 m, the holo scoreboard over the backstop.
    - **Side ranges (Aim Lab drills): 4 indoor rooms**, not open-air yards.
    - **Grenade yard:** south-west, against the cliff, next to the side ranges.
    - **The Yard: the fjord range replaces it.** The fjord range becomes the gun range; The Yard goes once the fjord
      range works.
    - **Movement course:** all of it, moved onto the shore; the jetpack gap becomes a water inlet.
    - **Snow and ice get their own surface types** (footsteps, impacts, bullet marks).

37. **The fjord range after the first playtest (2026-10-13).** With a reference screenshot of a console and score
    board from another game's range (function and layout only; our design stays original): "the map feels kinda cheap,
    also, the big range not each lane hast to be a range, it should just be one, the holo should be closer and the
    consols dont show for half of them, concosle can be more like this and the point halo much simpler".
    - **Art:** the range "feels kinda cheap". It needs the real art pass toward the concept (the next step).
    - **One big range:** the main range is ONE station with one console, not eight lane stations.
    - **Boards:** closer to the player, and much simpler: big SCORE and REMAINING numbers, little else.
    - **Consoles:** half of them don't show (a bug). They should be a physical, angled screen at bench height in front
      of the shooter, with the drill's start and options on the screen itself, like the reference's layout, in our
      own style.

38. **Landfall Valley: terrain and bridges first, POIs paused; one version of each map; new names (2026-10-13).**
    The user: "could we fix the terrain on the extraction map now? make sure we only how one version of the map in the
    game, and give it a proper name, like we have been focusing on the poi but lets pause that just fix the terrains
    and like the bridges and so, then we can already use the map and add any poi we still want".
    - **The extraction map is now LANDFALL VALLEY** (lore: the first planet the colonists build on, where they made
      landfall).
    - **POI work is paused.** Fix the terrain, the bridges, roads and river crossings so the map is usable now; POIs get
      added later.
    - **One version:** "Showhome v3 full" leaves HOST GAME (its area lives inside Landfall Valley as the hot zone).
      Showhome v3 and Showhome v3 (opt) both stay until the user has compared their fps.
    - **Renames:** the old Showhome (v2) stays and becomes **MODEL ROW**; WERVIK TOWN becomes **OLD HAVEN** (lore: the
      colony's first town). **Wervik (test) is removed.**

39. **The version line, a good-looking launcher and an account page (2026-10-13).** The user: "can we make it ingame
    shows the same number like the launcher? can we make the laucher good looking, have an account page where use can
    delete and watch their data, (are name chances possible? maybe we work with id's and use a display name) can they
    move their account to other devices? how do we make sure it can only be online one at a time?"
    - **Version:** the game's version line shows the same version number as the launcher's release (no more fixed
      "v0.1.0-proto").
    - **Launcher:** a real visual design, in the game's menu style.
    - **Accounts (answers):** IDs plus a changeable display name (as today). **Newest sign-in wins** when one account is
      on two devices: the older device is told it was signed in elsewhere and goes offline. **Move an account** with a
      pairing code over an encrypted link, plus a password-encrypted backup file. **Delete my data** wipes everything on
      the device and asks every friend's game to forget the player (best effort, and the page says so). **Stay
      serverless.** An account page shows the player all their data.
    - **The launcher's own look (later the same day):** "dont use same art in launcher like in game pls". The launcher
      gets its own visual identity and art; it does not reuse the game's menu art.

40. **Finish Landfall Valley, a battle royale test mode, and finish the inventory and loot (2026-10-13).** The user: "i
    meant to finish the map, like the path textures tree placement the riverbanks and the bridges the hay or corn
    fiels tracktors in the field etc you can use trellis to make the last needed propts finish off the highways with
    cars etc, like fully, so its is play ready just leaving out any poi that has to be build", and "lets just make a
    battle royal mode to test the map out, palyers choose frame and pistol, and we should finish the inventory and the
    loot boxes so players can find the loot a cirlce that closes that does dm outside the cirlce alot, maybe some
    spawn places it just spawn on the floor".
    - **Landfall Valley, play ready:** path textures, tree placement, riverbanks, bridges, hay and maize fields,
      tractors in the fields, the highways with cars, and anything else the open map needs. POIs that still have to be
      built stay out. TRELLIS may make the last props needed (vehicles and small or organic props only; never
      architecture or the map itself, item 11).
    - **Battle royale (a test mode for the map):** players pick a frame and a pistol, then find the rest. Loot boxes,
      plus loot that just lies on the floor at spawn places. A circle closes in, and outside it the damage is heavy.
    - **Inventory and loot boxes are finished** (item 30's design), so players can pick up and carry what they find.
    - **Battle royale, the user's answers:** solo first (squads later); players enter by **drop pod** after picking a
      landing spot; about **15 minutes in 6 circle phases**, with heavy damage outside from the start; bots "if its is
      easy to make the bots move and a bit smarter otherwise no bots".
    - **Loot rolls, the user's design:** "loot should be split in rarity yes, and each loot check should first check rarity
      then item in that rareity so increasing the loot pool doesnt fuck with the percentages, also should we make it so
      some loot boxes have a higher chance at better loot if so the lootbox check itself should do the 7bag algo right?
      so if we say the bag contains 7 items with 1 good one, and it pull 7 items the good one should be in it be the
      boxy doesnt always pull 7 right?" And: loot is only rolled when a box is opened, against ESP hacks.
      - Two-stage roll: rarity first, then an item within that rarity, so adding items never shifts rarity odds.
      - Box tiers with better rarity odds.
      - A shuffle bag per box: a box type has a bag of rarity tickets (for example 7 with 1 good); the box draws its
        pulls from it without replacement, and a box doesn't always draw all of them.
      - Contents are rolled when a box is first opened, kept on the host, and sent only to the players looking into
        it.
      - **Revised (the same evening):** the rarity check runs **top-down with a fresh roll at each step** (legendary
        2 % → epic 15 % → rare 25 % → uncommon 35 % → common); the first hit is the rarity, so only the top step's
        number is its real share. Instead of ticket bags, **better boxes raise their own per-rarity chances** (for
        example an epic box rolls epic at 35 %), the user's "whatever is more easyly tunable". The shuffle bag is
        dropped. The data shows each box's real odds for tuning.
      - **Tickets come back, as item slots with their own odds:** "the ticket bag can stil lbe used like a box can have 2
        tickets with the better ods or then 4 with the bad odds then that box can have max 6 items, for each box we make
        a ticket bag with the max items it can hold". **Item types first:** "for the extrextion we also need to set item
        types per box right some boxes only drop one type like the ammo box but like the duffel has multiple types do we
        first roll for the type of items in this case? so the odds can be tuned per item type?" Yes. The roll per item:
        draw a ticket from the box's bag (the bag's size is the box's maximum; a box pulls a random count up to it,
        without putting tickets back) → roll the **item type** by the ticket's type weights (an ammo box's tickets are
        all ammo; a duffel's mix) → roll the **rarity top-down with that type's chances**, raised by the ticket → pick
        the item within that type and rarity.

41. **Item models, one simple halo, and robot heals (2026-10-14).**
    - **Item models:** "pls do". Every item that can lie in the world gets a small, stylized 3D model (not sprites).
      The inventory icons are rendered from the same models. TRELLIS may be used where needed (soft gear such as
      bags and rigs; never architecture or maps).
    - **The halo, simplified:** "just one type, and a slot for the torso, head, legs and arms with each the tiers
      players can swap them out, dorp them etc". There are no more core types and no more halo presets. The halo is
      four separate pieces (HEAD, TORSO, ARMS, LEGS), each an item of its own with a tier (I-IV), in four slots.
      Players loot, equip, swap and drop each piece. The weight class is still the sum of the tiers, and everyone
      can still read it from the halo.
    - **Heals:** "lets out bleedign in the battle royal just full heals and shield and heal and shield per body part,
      also they should be in the robot lore them so shield and repair kit maybe?". The battle royale has **no
      bleeding**. It has four heals: a full repair, a full shield, a repair for one body part and a shield for one
      arc. Every heal gets a name that fits robots (repair and shield instead of medical names).
    - **Merging halo pieces to upgrade (the same day):** "in battle royal and i think later the extracion i would like it
      if you can just drop holo parts for the same body type onto each other to upgrade this would award fighting".
      Dropping a halo piece onto another piece of the same body slot merges them into a stronger one. It is on in the
      battle royale, and a data switch for extraction is left off for now.
    - **Replaced: halo cores instead of pieces (the same day).** Asked whether each body part could have core sockets
      instead, the user chose cores: "use cores but maybe also up to 8?". The halo is HEAD, TORSO, ARMS and LEGS, each
      with **8 core sockets**. One loot item, the **HALO CORE**, is dragged onto a body slot in the inventory (and
      dragged back out). Every core adds shield capacity to that part, and **every 2 cores raise its tier by one**, so
      tiers stay I-IV for penetration, colours and the weight class. Both numbers are in data. There are no halo pieces
      and no merging. Dead players drop their cores.
      **Refined:** "could we make it legs and arms also go up to tier 4 but just with less cores". **Head and torso have
      8 sockets** (2 cores per tier); **arms and legs have 4 sockets** (1 core per tier, no half steps). All four parts
      reach T4, and a T4 arm or leg acts like any T4.

42. **No halo above players: a SCAN instead; REARVIEW loses its mirror (2026-10-14).** The user: "should we remove the
    halo above the players and just give each player the hacking skill? with a cooldown that shows the shield of the
    player they are aiming at? ... only after keeping them around their crossair for a bit? this way it cant be use in
    fights, you still get the hit animation but can be use form longer range?" The answers:
    - **Scan everywhere:** no halo is drawn above any player in any mode. This replaces the old hard rule "everyone can
      read an enemy's weight class from their halo" (CLAUDE.md is updated).
    - **The SCAN skill (every frame):** hold the crosshair on an enemy (a small cone, line of sight) for about **1
      second**. The scan then shows their per-part shield (tiers and cores) and weight class for a few seconds. A
      cooldown follows (about 10 s). It works at any range, and through scopes. The shield's hit flash and break
      effects stay.
    - **Warning:** the scanned player gets a warning (SCANNED and the direction). "maybe make it editable so we can later
      disable it with a skill or frame": whether a scan warns is a data setting per frame or skill.
    - **REARVIEW:** "remove the rearview on that one frame it kinda weird to play with will give it a other vision
      skill, later". The rear-view mirror is removed. Its new vision skill comes later.

43. **Extracts are planet-side beam stations (2026-10-14).** The user: "extreacts would be like the beam me up tech form
    startrek build would need recievers plannet side and thats why on dead we can only uplink the mind and small amount
    of items". A frame's own link carries only the mind and a few items (the safe pocket) when it dies. A whole frame
    with its rig, backpack and loot goes up only through a station on the planet, and those stations are the extracts.
    Frames come down by drop pod and go up by beam. Rigs and backpacks are the colony's own gear, which frames
    scavenge and wear. Written into `design/LORE.md`.

44. **Friends choose where the game goes (2026-10-14).** The user: "can you make the launcher so they can choose where
    they downlaod the game", "my friend just dont have space on their main drive". The launcher asks before the first
    download: INSTALL's dialog and PLAY's "Where the game goes" card show the game folder, the free space on its drive
    and the game's size, with **CHANGE…** (the Windows folder picker; `D:\Games` becomes `D:\Games\SHARDLINE`). The
    first download waits until the player confirms (INSTALL, RUN WITHOUT INSTALLING, DOWNLOAD HERE or UPDATE).
    Downloads, staging and versions all go to the chosen folder; only the launcher stays in
    `%LOCALAPPDATA%\SHARDLINE\launcher`. **PLAY > This PC > MOVE…** moves an installed game later (it asks first and
    shows the size and the free space).

45. **SCAN off for now; no magazines in the battle royale (2026-10-21).** The user: "disable the player scanning for
    now". The SCAN is switched off in data (`frames.ron` `scan.enabled: false`): nothing scans, no ring, no SCANNED
    warning, the setting is greyed. The code and numbers stay; the shield's hit flash is how players read a shield.
    And: "in the battle royal lets just skip magazines, just having the bullets should be fine with no packing
    magazines just having to reload after the amount of bullets shot in a magazine". In BR guns hold their own
    magazine; loot carries loose rounds per calibre and a reload takes rounds from the inventory up to the gun's
    capacity. Extraction, TDM, FFA and the range keep magazines.
