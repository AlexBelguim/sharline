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

46. **A flat, bright style test; the big maps' lag (2026-12-03).** The user, with two screenshots of a low-poly,
    flat-shaded, candy-coloured game: "what do you think of the asset style is to complicated to keep building? should
    we switch to something more like these images? like it curretnly find a little o dark and somber wanted like a
    valorant style escape form tarkov but it getting like to real and dark". Then: "yes, style test, and the lag is on
    the big maps".
    - **A style test, not a switch yet.** On Showhome v3 only, as a third option next to VIBRANT and ORIGINAL, so it is
      judged in game and nothing is deleted: TEXTURE STYLE **FLAT** (one bright colour per surface, no surface detail,
      no black) and LIGHTING STYLE **BRIGHT** (a lighter day, light coloured shadows).
    - **What is taken from the references:** flat colour instead of detailed textures, big simple shapes, bright
      sky-lit scenes, coloured shadows, a saturated palette. **What is not:** their candy saturation everywhere (the
      environment must stay calmer than the players) and their toy proportions. The references are another game's
      art: principles only, nothing copied. The geometry, the guns and the frames stay as they are.
    - **If the user likes it,** the next steps are theirs to call: the other maps, the palette in `STYLE_GUIDE.md`, and
      whether new assets are built flat from the start (no texture, normal or height maps).
    - **Lag:** it is on the big maps (Landfall Valley, Old Haven), not on Showhome.

47. **After the style test: no more TRELLIS art, finish the battle royale (2026-12-03).** The user, after seeing FLAT
    and BRIGHT on Showhome v3: "so that map was already mostly fine", "should we now make the cars and other terlis
    asset into this style and maybe fix some of the placements of the asset inside the houses", "finish up the battle
    royal map so it isnt as empty we no longer use terlis art", "the inside walls all looking flat fucsk with depth and
    the placement of the drops in the battle royal need to make sense, and make it so the battle royal is actualy fun
    and playble".
    - **Showhome v3 is mostly fine as it is.** The flat set changes little there; it stays a switch.
    - **No more TRELLIS art** (this ends item 11's "placeholders"): every image-to-3D asset in the game is to be
      rebuilt in the flat style. In the catalog that is all 38 vehicles, the backpack and the duffel bag.
    - **Flat interior walls must still read in depth.** With flat colours the walls of a room were one shade.
      Faces that point different ways must differ in shade, indoors too.
    - **House interiors:** some prop placements inside the houses are wrong and are to be fixed.
    - **Landfall Valley (the battle royale map) is too empty** and is to be finished.
    - **Battle royale:** where loot lies has to make sense (it is scattered at random around each place now), and the
      mode has to be fun and playable.

48. **Harbour Yard, the first map finished in ink and cel (2026-12-07).** The user picked the "ink and cel" style and
    the harbour theme for a TDM/FFA map about twice Showhome's size: "only finish wiht the new ink and cel style first",
    and it "should be fully worked out in this style, fully done so the map would be the first piece of fully done
    progress". A VIBRANT / ORIGINAL (textured) version of the same map is set aside for later.
    - **The yard crane works in play.** "i wanted to crane in the playing field to move and, actually move some
      contairs to make the playing area more interesting". Its trolley runs along the beams and moves a 20 ft box
      between two spots north of the tower and back, so that cover changes during a match. The legs and beams stay
      put: they are the high ground. It runs on the match's tick, so every player collides with the same box.
    - **The warehouse is to make sense as a building:** its mezzanines are storage decks in the back corners, clear of
      the roller doors, and its stairs are open steel stairs with no solid sides ("stairs like that dont normaly have
      walls right?"). Windows have glass; doors look like real doors.

49. **Harbour Yard round 4: a working port, and a bigger map proposed (2026-12-07).** The user, with screenshots of
    lines fighting on the ground, the mezzanine trim and a door's hinges: "these lines flicker over each other",
    "should the tracks not be real models?", "i meant for the yellow crane to move also by itself left and right", "the
    boat maybe needs to look a bit better and something is floating overthere", "the blue crane wheel are in the wrong
    direction", "the forklift look good maybe do the same for the trucks", and "make the whole layout work for a real
    harbor like trucks should be able to be loaded byt the yellow crane right?", "i want trucks to drive and be loaded
    unloaded drive off like it should feel like an active automatic harbour".
    - **No flicker:** paints that lie on others are layered (lifted a few millimetres and depth-biased), and a test
      checks the whole map for faces of one layer sharing a plane.
    - **Crane rails are models,** not paint: a base plate, a web and a head, clipped down, for the yard crane and the
      quay cranes. The quay cranes' bogies roll along their rails.
    - **The yard crane drives east-west** between three stops, each with its own 20 ft box that it shifts north-south.
      Players standing on it ride it. It is still a function of the match's tick (nothing is sent).
    - **The quay cranes load and unload trucks.** Each has two trucks that come round the terminal on their own loops:
      one takes a box off the ship and drives off with it, the other brings one to load aboard. More trucks drive the
      public road. The trucks are detailed like the forklift, tractor and trailer bending at the fifth wheel. All
      scenery: no collision, not networked.
    - **The ship looks more like a ship:** a curved, flared bow with a raked stem and a forecastle, a cut stern,
      railings, anchors, draft marks, a radar mast and a funnel with exhausts. Its fenders, which hung in the air between
      the quay and the hull, now float between them, chained to the quay.
    - **For now, Harbour Yard's own crane loads no trucks:** a truck would need a road through the play space. In the
      bigger map it would. This was Claude's call, not yet the user's.
    - **A bigger map for a moving-front mode is proposed, not decided:** "make an extend version of the map that would
      also include the boat and the yellow crane areas and the street and the 2 other depos", "made for a seige like
      gamemode our how ever the starwars battlefrond gamemode is called where you captor a point then move on to the
      next and the battle field keep moving". The proposals are `design/maps/harbour_front/LAYOUT.md` (Harbour Front)
      and `design/systems/FRONTLINE.md`. The user still has to choose the mode and answer the open questions there.

50. **FRONTLINE is a tug of war (2026-12-07).** Asked to choose between a two-way tug of war and a one-way attack and
    defend (ASSAULT) for the moving-front mode on the bigger harbour map, the user picked "Tug of war". So FRONTLINE is
    the tug of war of `design/systems/FRONTLINE.md`: one live post at a time in a chain of five, neutral when it opens;
    capturing it pushes the front one post toward the other team's end, and the front moves both ways. ASSAULT is not
    built.
    - **Claude's calls, not yet the user's,** on the other open questions, so the build can start (each is one data
      value or a small change later): 5v5 (today's cap of 10); trucks push and never hurt; a fresh deathmatch loadout
      each life, with a gear point of catch-up for the pushed-back team; the link weakens and hurts outside the active
      area; one 15-minute match from the middle, no halves.

51. **Worn armor: the halo's parts show on the body as plates (2026-12-07).** The user: "can we now make wearable armor
    work". Asked how much worn armor should tell other players, they picked **parts and tier**; and they agreed to
    plates built in code on the bones, one set for every frame.
    - **What shows:** each halo part with cores wears stylized plates in the ink-and-cel look. HEAD: a crown, then the
      nape, ear guards, a crest. TORSO: a chest plate, then the back, flanks, a collar. ARMS: forearm guards, then
      pauldrons, biceps, elbow cops. LEGS: shin guards, then thighs, knees, hip plates. A higher tier adds plates and
      makes them bigger and thicker, and a strip on each plate glows in the tier colour (I white, II blue, III violet,
      IV gold). `game/assets/data/armor_look.ron` holds the numbers; `val_etf` `render/armor.rs` builds them.
    - **Everyone reads tiers again,** from the body this time. This changes item 42's privacy: each part's tier now goes
      on the wire with the loadout (the scoreboard and lobby show other players' tiers again too). Cores, capacity and
      how much shield is left stay private; the hit flash still shows the shield breaking.
    - **One set fits every frame:** the plates ride the UE5 mannequin bones and are sized from each body's measured
      shape (`tools/armor_fit/fit.mjs`), so item 24's worry ("bolt-on plates would need modelling per frame") does not
      apply. A new frame needs one measured line in `armor_look.ron`. The hover frame is still hidden and wears Rain;
      its legs' plates go on its thruster when it is modelled.
    - **First person:** your own body is not drawn, so no helmet in your view; your arms show their forearm guards.

52. **New maps, machines and bots: the first answers (2026-12-07).** After the design run, the user answered the first
    question form:
    - **Player frames:** re-colour all four to flat palette colours on the cel material, so they match the ink-and-cel maps.
      No new models.
    - **New guns:** an energy beam rifle and a pump shotgun. The LMG, battle rifle and machine pistol are not wanted now.
    - **Bots:** start the bot upgrade now (`design/systems/ENEMIES.md` part A, `AI_TECH.md` build step 1).
    - **Machines:** HOUND (the quadruped) and SKITTER (the swarm) are built first. Machines appear in extraction raids
      and PvE **and as a third side in TDM/FFA**. Their sensor light shows their state, intact parts drop as salvage,
      and bots make audible callouts. Machines attacking bot players was not chosen.
    - **The ice station is RIMEWELL.** It keeps the lore that halo cores are grown from "rime glass" in deep ice, and
      station power wakes turrets that shoot everyone. It drops chill, slower open-sky extracts in a storm and visible
      drop-pod trails.
    - **The underwater city is LANTERN REEF.** Some glass panels crack (not all glass is bulletproof). The boss UNDERTOW
      also appears in PvP raids. The surface buoy stays scenery, players can't seal pressure doors, and there are no
      tattling mowers.
      - The user's idea: "maybe a breach point in the underwater city that floods a street or area and spawns those
        robot eels as a wave or raid objective."
    - **Players:** keep the cap at 10.
    - Still open: committing the uncommitted work (the user skipped the question, so nothing is committed).
53. **Lootable containers: every door, lid and drawer opens and closes (2026-12-08).** The user approved the 35
    containers (`design/systems/CONTAINERS.md`, `harbour/containers.rs`) with one change, in their words: "could we
    make it so every level in the cashcard can be opend and closed same for the cash card and maybe some of those with
    double doors, and can be closed again? all containers so people who take some extra time are more sneaky".
    - **Every moving part opens and closes on its own:** each drawer of the cash cart, filing cabinet and similar, each
      leaf of a double door, and every lid and hatch. Any player can close it again, so a careful looter can hide that
      a container was searched. The open state is per part, decided on the host and replicated. A container shows
      open only while a part is open, which replaces "show open once someone has opened it".
    - **Loot profiles:** add the new ticket profiles `parts`, `frame` and `explosive`.
    - **Glow:** `LinkGlow`, `CoreGlow` and `GrowLight` are emissive.
    - **Put the containers in the game now.**
    - **Loot spawn points (the user's request):** each map gets spawn points, with chances for both the amount and the
      type of containers. For example, how many cabinets there are, and some cabinet drawers being empty. Loose loot on
      shelves and desks gets spawn points too. Spawn points can be placed in a builder mode in the game, or by Claude.
    - **Battle royale magazines:** the user noted that the BR still uses no magazines, only loose ammo (DIRECTION_LOG
      45), and suggested "maybe magazine size upgrade". **Decided: yes, add it** (2026-12-08): a BR item that raises a gun's capacity, with no exact counts shown.
54. **Playtest round: the UI, Harbour Front and trucks under the yellow crane (2026-12-08).** After playing the build
    with the machines, new guns and bots, the user noted: the UI isn't restyled yet; the extended harbour isn't there;
    "the smarter bots ... still feel like bots with constantly strafing"; "for free for all it should have different
    spawns and check for line of site before spawning"; shadow flicker on the crane rail, the quay edge and the fence;
    and no trucks driving in under the yellow crane. The user then chose:
    - **Build the ink-and-cel UI now** (`design/ui/ink_cel/`), following its implementation plan, with CANON's
      recommended answers to its open questions (paper menus, ink HUD, crane yellow as the only call to action,
      rounded 6 px corners) until form 2 says otherwise.
    - **Build Harbour Front as proposed** (`design/maps/harbour_front/LAYOUT.md`, for FRONTLINE, DIRECTION_LOG 50),
      with its open questions on the recommendations.
    - **Trucks drive in under the yellow crane in Harbour Yard too,** not only in Harbour Front. This reverses
      Claude's call in DIRECTION_LOG 49: a truck lane now runs through the play space, so the yard crane loads and
      unloads real trucks. They push players and never hurt them.
    - Being fixed: bot movement (less constant strafing), FFA spawns (their own set, never in an enemy's line of
      sight), and the shadow flicker.

55. **Faster map work: a build queue, layouts in data, one builder mode for people and agents (2026-12-08).** Map
    agents spent about 75% of their time waiting on builds: seven builds at once filled the 32 GB of RAM, and every
    layout tweak meant a rebuild, because the new maps' shapes were Rust code. The user chose:
    - **Builds queue,** two at a time (`tools/build_queue.mjs`), instead of all running at once.
    - **Map layouts move into data** (`assets/data/new_maps/<map>.ron`), so layout tweaks reload in the capture server
      without a build.
    - **One builder mode for human and agent builders, started now:** the Showhome v3 build mode
      (`vetf_sim::build_mode`, `build_editor.rs`) opens on every map, gains blockout pieces (box, ramp, stairs, wall)
      with paint, takes the loot builder in as a tab, and agents propose changes that the user accepts or rejects
      per item in the editor, with a picture of each proposal from the capture server.
    - After this batch: the faster linker and dynamic linking, and splitting the maps out of the big crate.
56. **Map line-up: Old Haven retired, a capital city designed, older maps to restyle (2026-12-08).** The user: "retire
    old haven for now". OLD HAVEN (`wervik_town`) keeps its files and its id (`--host wervik_town` still loads it) but
    has no card in the console or HOST GAME (`retired: true` in `maps.ron` and `maps_wervik.ron`; remove it to bring
    the map back). The user also asked for a **futuristic capital city centre**: "with skyscrapers etc, futuristic of
    course, not every level or building enterable, a bit like streets in escape from tarkov". It is being designed now
    (`design/maps/capital_city/`) and built after this batch with the builder. After this batch, Landfall Valley and
    the showroom (Showhome v3) get restyled to the new look. The user then retired **Model Row** (`showhome`) and the
    **Showhome v3 copy** (`showhome_v3_opt`) the same way: "retire model row and the showhome copy too". The default
    host map is now Harbour Yard.
57. **Trading, crafting and contracts with no wiki (2026-12-08).** The user asked for a trading and crafting mechanic,
    "so we have some more barter items or crafting items we could find in raid", and for active missions to show "in
    the inventory and their markers on the minimap so it isn't like other extraction shooters where you need the wiki
    on the other screen". Being designed first (`design/systems/ECONOMY.md`): traders and barter, crafting in the ship's
    workshop, new barter and crafting items, contracts with a CONTRACTS tab in the inventory, item tooltips that list
    every use of an item, and objective markers on the minimap and big map. It is built after the user's answers.
58. **The open design questions answered (2026-12-08).** The user answered `design/systems/CANON.md` section 10,
    questions 1-60. The recommendation was taken everywhere except where noted here.
    - **Story:** THE QUIET WORLD spine; SPARE as a late reveal; a choice at the Crown (SILENCE or RECOVER) with
      SILENCE as the canon; `design/LORE.md` is rewritten from the lore bible; every proposed story name is kept;
      the tether's top is **the Crown**; HULLFALL's relay is **the Listener**, OPALINE's dome **the Opal Dome**;
      HULLFALL is a colony hauler carrying a relay of the players' own people; the Castaway's choice stays, with a
      consequence later.
    - **Map names:** HOLLOW SUN, HULLFALL, OPALINE as proposed. **The tether map is SKYFOOT** (not PLUMB LINE).
      Placement of the new maps on the bodies as proposed.
    - **Bosses:** KELVIN (RIMEWELL raid boss) with SNOWBLIND as a campaign elite; THE DISPATCHER (SKYFOOT) with
      ASCENDER as the campaign finale; THE CASTAWAY (HULLFALL) with THE SHEPHERD as a mission boss; **THE COMMODORE
      on OPALINE with THE PURSER as a mini-boss.** A boss is in about a third of PvP raids, **and the user wants a way
      to make sure of a boss in the middle or late raid for players who farm them**. Settled the same day: a **boss lure**
      per map (for example a signal flare for the Commodore), crafted or bought, "not super expensive", and **used
      right at the start of the raid**, so the boss then comes in the middle or late raid where players never see it
      spawn. The Dispatcher boards the climber **only in the campaign**, never in PvP.
    - **Machines and bots:** LOOKOUT and PICKET next; the map docs' local machines are skins and small changes of
      roster units; **SKATE, the aquatic drone, is built with LANTERN REEF**; REGULAR bot skill by default, one
      skill picked by the host; the unlinked-scavenger NPC frame is built.
    - **Campaign:** squads of up to 4; a loaner kit or your own (which you can lose); STANDARD, HARD and IRON; pod
      respawns after a wait plus squad reboots; link level +1 at the ends of chapters 1, 3 and 7 plus cosmetics; a
      fixed chapter order; the prologue on a scrap robot with a gun; the first slice is NIGHT SHIFT on Harbour Yard;
      the exact-ammo setting as a campaign host setting, off by default; a short film after the Crown ride first;
      allied machines only scripted in 6-3; text with glyph sounds first; a wide campaign card at the top of the map
      grid.
    - **New maps, shared rules:** a small "map key" item kind; raid lengths and sizes as each map doc proposes;
      **TDM cut-outs are added** (RIMEWELL's drill pad, OPALINE's atrium) next to extraction and the campaign; deep
      water shorts a frame, waist-deep slows, rivers at fords only; **falling overboard on OPALINE kills**; long falls
      stay, every layer change has a lift, ladder, zipline or ramp; up to 4 bots fill a raid below the cap.
    - **Per map:** HOLLOW SUN's power can be cut again after BLACK START, the vent every 6 minutes, and **the haul
      trucks and the PURGE button are built now**; RIMEWELL's whiteout as proposed and thin ice as slush; HULLFALL's
      Bow settles three times and the relay counts as one extract; OPALINE's list resets each raid and the power
      switch stays; SKYFOOT's slack lever, climber ride and dust fronts and gusts as proposed; every other small
      map detail as its doc proposes.
    - **Ink-and-cel UI (61-67):** the user, after seeing the mockups again: "the mocks seem great for the ui". All
      recommendations: paper menus with an ink HUD; crane yellow as the only call-to-action colour, with tier IV gold
      moved further off it; rounded 6 px corners; the Barlow Condensed 800/900 weights downloaded (OFL); the new UI
      OUTLINE and HUD SURFACES settings; no runtime switch back to the old skin (git is the way back); all four new HUD
      pieces (compass, objective tracker, uplink countdown, world pins).
59. **The capital city and the economy answered (2026-12-08).** The user answered the capital city's 12 questions
    (`design/maps/capital_city/MAP.md` 15) and the economy's decisions (`design/systems/ECONOMY.md` 12). Recommendations
    were taken except where noted.
    - **Capital city:** the name is **CHARTER CROSS** (id `charter_cross`; not HIGH HAVEN). Extraction first,
      FRONTLINE second, a small BR test later. **Bigger than the proposed 720 × 600 m** (the coordinator's working
      size: about 900 × 750 m, 0.68 km², until the user says otherwise). All eight deep buildings, built core first,
      with about 40 % of the shops open. **Night** (not golden hour): the city's lights, signs and windows carry it.
      The curfew every 7 minutes for 75 s; the Treasury opens only in a curfew or with the VAULT CARD; THE BAILIFF in
      35 % of raids; the Skyport once a raid, 4 seats, anyone can board; 10 players, 30 minutes; **the empty
      driverless buses as moving cover are built now**, not later; a ceiling at 40 m with no reachable roof above 24 m.
    - **Economy:** all as designed (MARKS plus barter, five traders, standing I-IV, 60-minute restock, no player
      market; the contract rules and the 14 contracts; the workshop; no economy outside extraction), except that
      **contract markers default to EXACT** (AREA stays a setting, and the host can still cap them to AREA ONLY). A
      boss lure tells others only through the world. Build order: the stash and first extraction raid, then E1-E5.
60. **Lantern Reef's deep water slows and hurts; fly-throughs, then finish the maps (2026-12-08).** The user: "Deep
    latern should slow you down and dm over time" and "finish completely and maybe for each first give me a video fly
    through showing off the maps".
    - **Deep water on LANTERN REEF:** it keeps its slow (speed x 0.6, floaty jumps, no jetpack or slide) and now also
      damages over time. Since the whole outside is deep water, the coordinator's numbers keep a crossing between domes
      a cost, not a death: the frame's seal holds for `deep_seal_s: 8` s, then the short does `deep_shorts_hp_per_s: 3`
      to health; `deep_seal_recover_s: 4` s in dry air (or out of deep water) fills the seal again. All three are data in
      `new_maps/lantern_reef.ron` `water.deep`, tunable after playtests. The HUD shows the seal as a bar, never a number.
    - **Fly-throughs:** capture mode gets a fly-through (a camera path rendered to frames, then an MP4); every new map
      gets one before its hookups. Videos go in `art/mocks/maps/<map>/flythrough.mp4` (Git LFS).
    - **Finish completely:** every "request for the coordinator" in the five maps' BUILD_NOTES gets built (movers,
      switches and doors, extraction, loot, interiors, water in movement, weather and effects, lobby cards, the sky
      dome, the `plumb_line` → `skyfoot` rename).
61. **Free runs scrap into frame parts; upgrade-gated extracts; the fleet idea (2026-12-08).** The user: "Yes scrap them
    into frame parts", answering LORE.md's open question and the coordinator's offer of extracts that need a frame upgrade.
    - **Free runs:** a scrap robot that extracts comes home **in part**: its loot beams up as usual and the robot is broken
      down into a few **frame parts** for the frame constructor (LORE.md's proposal, now decided).
    - **Frame upgrades and upgrade-gated extracts:** frame upgrades are built at the frame constructor from frame parts and
      fitted to a frame. Some extracts need one (a deep seal, a heat shield, a tether clamp, ice spikes, a pry jaw: one per
      map to start). Rules: every player always has an ordinary way out (an upgrade extract is quicker, safer or closer,
      never the only one); a carried upgrade is visible on the frame; an upgrade costs a choice (a slot). The extraction
      system gets a "needs upgrade" condition. Design: `design/systems/FRAME_UPGRADES.md`.
    - **The fleet (user ideas, not decided; the coordinator's proposals wait for the user):** the ship folds space around
      and inside itself (the lore's FTL, and an inside bigger than the outside: upgrades add rooms without changing the
      clean, monolithic outside); several linked ships or bases as a small base builder; when the player is away a base
      lands on a planet (or, with an upgrade, stays in space later on) and can be raided there by humanoids or robots,
      later by players; unlimited bases, each one steeper to get; mining a planet's minerals after clearing a site;
      procedurally generated clean-up missions; a building that runs several mind copies at once to bring back random
      parts. Whether the base builder is 3D or a 2D management view is open.
62. **The base builder's shape (2026-12-08).** The user: "the basebuilding can be like galaxy life with turrets etc but I
    would also like not build time gate kept but recourse not really a build limit per kinda building some buildings
    that interact and need to be in a certain range of each other the main building says how big the era is some
    building have drones moving things around and we should have camps to train troops to defend and the later raid
    other basses ... or instead of drones we need to place some kind of roads".
    - Like Galaxy Life, with turrets and other defences. Building is gated by **resources only**: no build timers, and
      no hard limit per kind of building.
    - Some buildings work together and must stand **within range** of each other.
    - The **main building sets the base's area**; upgrading it grows what can be built on.
    - **Logistics, open:** drones that carry things between buildings, or roads the player places. FLEET.md asks it as a
      question with a recommendation.
    - **Troop camps** train troops that defend the base, and later raid other bases (PvE first, PvP later).
    - Design: `design/systems/FLEET.md` (being written).
63. **Maps as data: a kit in code, maps in data, pictures without builds (2026-12-08).** The user asked for the map code
    split into crates (being done), then: "Can we make it so the pictures doesn't need the full rebuild or why dont we
    build the build modes that each agent per map could use? This would be the best way to build maps right?" and, on
    the coordinator's plan, "Yes do that pls, would this also let people then build their own maps without coding
    skills?"
    - **The kit:** the detailed pieces the art passes draw in code (facades with windows, hull plates, cabins, rocks,
      trees, drifts, coral, kelp...) become kit pieces in the shared art library, picked by id with settings (size,
      window rows, paint, damage). New kinds of piece are the only thing that needs a build.
    - **Maps are data:** layout and dressing live in each map's data files (the builder's layer: `placements.ron`,
      the maps' `fill`), live-reloaded; agents edit data and get pictures in seconds from the shared capture server.
    - **Order:** the crate split first; then the four art passes resume and commit their work while one agent builds
      this pipeline alongside them; after that, map work is data plus pictures.
    - **Map making without code (the user's wish):** the same builder (F8) places and sets the same kit pieces, so
      the user, and later players, can build maps with no code. Still to come for a full map maker: a new-map flow,
      terrain tools, spawns, extracts and loot as builder markers (partly there), lighting presets, the builder's
      checks before play, and sharing a map as files.
64. **MAP_KIT answers: agents build, the user comments, players build their own (2026-12-09).** The user answered
    MAP_KIT.md's 12 questions:
    - **Who edits maps:** the agents build each map fully, in full detail; the user does not edit maps but
      gives **comments**, as **pins in the map** (a spot, a note and a picture; the map's agent gets the pin and
      replies when done). So a map has one base layer, the agents' (no separate user layer). "Will not happen at the
      same time agent builds fully in full detail and players can build their own maps later and I will only give
      comments."
    - **Agent edits:** agents change a map's base layer freely until the user marks it `released`; after that every
      change is a proposal the user accepts or rejects.
    - **Kit requests:** the user approves **every** kit request (new pieces, new tools, and new settings, merges and
      fallbacks too). A map never waits: it uses a stand-in meanwhile.
    - **Players:** they get the builder at release, limited: hosted and solo matches, TDM, FFA and range maps first, no
      extraction loot or contract progress on player-made maps. A player can **send a map to the user as a request to
      add it** to the game.
    - **A map workshop:** players upload maps and download others'; when someone hosts a custom map, everyone joining
      gets a warning and a way to download it. Where it is hosted (Steam Workshop or an own server) is decided later;
      the in-game side (the warning and the download on join) is designed now.
    - **Terrain tools:** later (phase 7). Terrain stays numbers in the map's data until then.
    - **Scatter rules:** live, with PIN for single pieces and BAKE to freeze a whole rule.
    - **The five maps** move fully onto the kit, zone by zone, before and after pictures matching.
    - **The old glTF props** (the Showhome kit) stay off the ink-and-cel maps.
    - **Fake cover** (decoration that looks like cover but stops nothing) is an **error for everyone**, player-made maps
      included.
    - **Kit thumbnails and a contact sheet** in the progress report, made whenever a piece lands: yes.
    - **Seeds:** rerolled per rule only, no REROLL ALL.
65. **Breakable glass, tough glass, and a material per part (2026-12-09).** The user: "Should we add pen value and
    distance to props and wall different decals for bullet hits. And. Like for wood. And glass pannels different
    destroyed stage?" Penetration by material and thickness (DESIGN_DELTAS 69) and per-material bullet holes
    (impacts.ron, wood along the grain) already exist; the user chose:
    - **Glass:** one hit shatters a pane. The shards fall and the frame is open to see, shoot and vault through. The
      host decides it and every player sees the same.
    - **Tough glass** (LANTERN REEF's pressure windows, station viewports): it cracks and takes holes but never falls
      out, and stops most bullets (CANON: not all of the reef's glass is bulletproof).
    - **Also:** see-through holes in thin materials, exit holes on doors, bullet holes for the new maps' materials (hull
      plate, rock, coral, fabric, plastic...). Every MAP_KIT piece carries a material per part (a cabin's walls wood,
      its windows glass, its roof sheet metal), not one per piece.
    - Built now by one agent, alongside the map passes.
66. **Maps need a story: points of interest, not scattered cover (2026-12-09).** The user, on RIMEWELL after its art
    pass: "the rimewell map make no sense to me? like those ramps are massive, also there is random crap all over, it
    should more like points of interest that make sense, a road around stuff a perimeter, a watch tower etc ... like
    stuff needs to have a story behind it why it is there if you know what i mean, like in escape from tarkov".
    - **Everything on a map has a reason to be there.** A map is a place with a history: who built it, what it was
      for, what happened, who is there now. Every point of interest follows from that, and so does the cover: vehicles
      abandoned on a road, a supply dump by the hangar, a collapsed fence, sandbags at a checkpoint.
    - **The layout reads like a real site:** roads connect the places people actually went; a perimeter fence with
      gates, checkpoints and watchtowers; utilities run where they would (power lines, pipes, fuel lines); open ground
      between points of interest is open on purpose, with a few landmarks and natural folds for cover.
    - **No evenly scattered filler.** Random scatter is only for natural ground detail (rocks, snow, scrub) and follows
      terrain, never as the map's cover. Big shapes (ramps, drifts, berms) are sized and placed for a reason.
    - Study how good extraction-shooter and other game maps make their places read (principles only; the designs stay
      original, CLAUDE.md).
    - RIMEWELL is the pilot: its layout is redesigned as a story with a plan picture for the user to approve before it
      is built (on the MAP_KIT kit, as data). The other maps are checked with the same lens after.
67. **Sightlines and weather are part of a map's design (2026-12-09).** The user: "this map can have heavy fog and
    snowfall limiting the visibility but maps should also take that into account that you dont want everyone to have
    visibility on everything like building and terrain need to limit what you can spot where, like there can be some
    sniper nests but those need to be like points of interest. maybe do some research on arc raiders maps and escape
    from tarkov".
    - Buildings, terrain and big objects break the long views on purpose: no spot sees most of the map, even in clear
      weather. Long lanes exist only where they are designed.
    - Weather (fog, snowfall, whiteout) limits visibility further on top of the layout, never instead of it.
    - **Sniper nests are points of interest:** few, each with a story, a limited field of view, a known way up and a
      counter (a flank, a blind side).
    - Research Arc Raiders' and Escape from Tarkov's maps for this (principles only).
68. **A real place, not a game map (2026-12-09).** The user: "and like intentionally built by people and not like a
    'game map' if you know what i mean like how paintball field feel"; and on filling the space: "how they fill the
    maps like the various smaller point of interest all over, how they make it not feel empty".
    - A map is a site people built for their own reasons, which players later move through. Nothing exists to be cover;
      cover happens because the site's own things stand where they would (a fuel bladder by the skiway, a snowcat by
      the garage). No symmetric or evenly spaced obstacles, no lone crates or walls with no purpose.
    - Placement follows function: buildings face roads and the wind, fuel stays a safe distance from living quarters,
      cables and pipes take the practical way, paths are worn where people walk.
    - Between the big points of interest, small ones with a one-line story (a lone cabin, a broken-down snowcat with a
      stash, a crashed drone, a cold camp) keep the map from feeling empty, spaced so open ground still reads as open.
    - Each map's design gets a "real place test" checklist (design/maps/ice_station/STORY_LAYOUT.md first).
69. **The story pass for every map; small stories, never "how did this get here" (2026-12-09).** The user: "also do the
    same story pass for the other maps, and like sometimes it can be like a stranded truck or something or like a
    random hobo camp but it needs to feel like something with a story behind it not like a random crate you think
    how the fuck did this get here".
    - Every map gets RIMEWELL's story pass (DIRECTION_LOG 66-68): HOLLOW SUN, HULLFALL, SKYFOOT, LANTERN REEF,
      OPALINE and Harbour Front. Harbour Yard stays the yardstick; CHARTER CROSS takes the rules into its design.
    - Small odd things are welcome when they carry a story a player can read on sight: a stranded truck with a flat
      and its load half taken, a squatters' camp with a tarp, a dead fire and a stash. A lone crate with no reason is
      not.
70. **RIMEWELL's story layout approved, with changes (2026-12-09).** The user answered
    design/maps/ice_station/STORY_LAYOUT.md's 12 questions:
    - **Approved; build it** on the map kit zone by zone, the Glass Yard and roads first.
    - **Security fence and two guard towers** round the Glass Yard: yes.
    - **The cliff:** the two 55 m drift ramps go. The user: "maybe some big ass lifts would work?" A big freight lift at
      the ice pier (how cargo came up off the ship) and a smaller man-lift by the slump, on station power; with the
      power off, players take the 9 m road cut or the gully.
    - **The train loop** runs the real haul roads and loses its south half: yes.
    - **Visibility:** clear weather 420 m now; a SNOWFALL phase (160 m) around each whiteout when the weather hookup is
      built. **One wind** from the south-south-east sets drifts, smoke and the skiway: yes.
    - **Zipline Z1** becomes the radar's supply ropeway, ending at a mast in the Cat Barn's yard: yes.
    - **The Old Hatch:** yes, built last. **The secure box** stays in the driller's cab.
    - **The Cat Barn stays 22 m,** but it needs a reason to be that tall: "maybe it has something on the second floor".
    - **No drop-pod husks** at spawns.
    - **Rules per map:** RIMEWELL's real-place test, small-places rule and sightline rules are a reference, not a
      standard; each map sets its own spacing and view distances.
71. **Harbour Front's story layout approved (2026-12-09).** The user answered design/maps/harbour_front/STORY_LAYOUT.md
    one by one, all as recommended except the kit pieces:
    - The hatch covers move to the Backreach (check the push to the ship in the playtest); the Backreach is new
      ground; the two sheds become the Freight Shed and the Bonded Store; BERTH 0 at the quay's east end, shut in
      team modes.
    - A raid map too, after its team mode is playtested; the upgrade extract is BERTH 0's lift with DEEP SEAL.
    - Weather phases (CLEAR 220 m, SEA HAAR, SQUALL, NIGHT SHIFT) are a host setting, CLEAR by default.
    - The decoy-loop story and the names (MV Sanderling, Freight Shed, Bonded Store, the Backreach, Cold Row, Box
      Clinic, Bait Box, Town Steps); Harbour Yard's scenery follows when it moves onto the kit; the stores hoist is a
      fourth way aboard.
    - **Kit pieces:** the user wants to see pictures (thumbnails) before approving each.
72. **The other five story layouts approved (2026-12-09).** The user answered each map's STORY_LAYOUT.md questions:
    - **HOLLOW SUN** (`design/maps/canyon_reactor/`): all as recommended. The rim fence and lip roll end the mesa-top
      sniping; six nests including the East Gate dust tower; the substation moves to Signal Edge; 450 m now, dust
      phases with the weather hookup; the Tip Squat empty now (30 % later); Swallow Row as a works camp; the names
      (Sunder Works, Dust Strip, Hush Queue, Left Luggage, Spoil Tips, rockfall year 131); X5 Stack Gallery (HEAT
      MANTLE) goes into the map's data; the Quarry Ramp becomes a skip incline (rideable later); its own spacing.
    - **SKYFOOT** (`tether_base/`): all as recommended. The Hush queue at the Lamp House; the tower roof closed and the
      ops deck shuttered west and north; the Shift Incline, the stuck Camp Hoist and the Rim Road; the spoil bank; the
      anchor fence with its south wall; the camp thinned to 24 cabins and Spindle in terraces; haze to 320 m now, a
      dusty-day variant later; earlier visitors on the ground; the Notch later; build the 22 small places, then walk
      it; the spacing rule replaces the cover-every-25 m test.
    - **HULLFALL** (`colony_wreck/`): all as recommended. The forest in five stands; the claim line as marks only;
      thickets allowed ("foliage can still cover, just don't stop bullets"); clear 520 m and the smoke-down now, mist
      and rain later; the Claimants; the lookout's bolted shutters; Unlinked camps as AI starts; Fire Road, Haul Road,
      First Camp, Freight Pad; the drive fin stays; berms with three dozer cuts; the deadman; the Anvil hoist after the
      switches (the cable-car stays stuck).
    - **LANTERN REEF** (`deep_city/`): all as recommended. Air pockets every 50-70 m along the tracks and the deep-water
      seal raised from 8 s to 12 s (amends DIRECTION_LOG 60); GLASS, BLOOM and one SILT STORM per raid, looks only (no
      push); silt and shell beds; scour berms with underpasses; five nests, the outside ones on a timer; the Hush
      queues shown; LISLE DEEP; the squat as props now; First Camp as a new building; the grid fill, huts and tube
      crates go; hoists on the reef; the two wrecked Claimant frames stay (bodies, not pods).
    - **OPALINE** (`cruise_liner/`): as recommended except the upgrade extract. Empty davits (the boats ran as tenders
      and never came back), salvagers and stowaways, the top deck in three rooms; **the frame-upgrade extract is a
      jammed lifeboat freed with PRY JAW** (not X5 Stores Pad); the linen chute later, the service core now; CLEAR and
      SQUALL plus DARK compartments; tough glass on the dome and lift cars, the rest breaks at one hit; tidy against
      mess with harmless bellhops; the stores lift works.
    - **Kit pieces, every map:** the user sees pictures before approving each.

73. **HULLFALL's crash site and the ground's look (2026-12-09).** The user, on the HULLFALL fly-through: "the fire smokes
    cant just be blobs right, also what is that random big yellow stair, the crash site looks to straicht and flat ...
    the hull is to square and uniform like doesnt really look lie a real crashsite", and "should the grass not have some
    kinda texture like the sea and maybe some 3d grass like same for other ground types?"
    - **Smoke:** no blob puffs. Fire smoke rises in columns that bend with the wind, thin and fade, in the cel style.
    - **The crash site:** the scar is not a ruler-straight flat trench. It curves and varies in width and depth, with
      ploughed berms, thrown earth and snapped trees along its edges. The hull sections are broken, tilted, buckled and
      torn, each different, not even boxes.
    - **The Furrow's yellow stair tower** (the derrick) reads as random: it goes or becomes something that belongs there.
    - **Ground look, every map:** the ground gets a pattern in its shader, like the sea has, per ground type (grass,
      dirt, gravel, sand, snow, rock), plus 3D grass and ground cover near the camera that fades with distance. Art only:
      it neither hides a player nor stops a bullet. This amends the 07 Dec rule that floors stay flat colour.

74. **Real relief, no slab ramps, clean terrain changes (2026-12-09).** The user, on a SKYFOOT picture (Spindle under
    the Rim): "why always those massive ramps, the maps kinda look flat and whereever train chances happen their are
    weird traingle artifacts".
    - **No massive slab ramps.** A level change is a natural slope, a graded road or track cut into the hillside
      (switchbacks where it is steep), a scree or talus slope, steps or a stair built by people, a ladder, a lift. A
      straight slab ramp only where people would have built one (a loading ramp, a quay ramp), at a believable size.
    - **Maps are not flat.** Open ground rolls: rises, hollows, gullies, banks, terraces, washes. Plateaus and rims
      have broken edges (bays, spurs, fallen blocks, talus at the foot), not a box wall along a straight line.
    - **Terrain changes read clean.** No sawtooth or stretched triangles where the ground steepens or two ground
      colours meet, and no hard polygon patches of colour: cliffs get their own rock-face mesh, ground colours blend
      along a broken edge, and the far terrain is not giant facets.
    - Every map; SKYFOOT and HULLFALL first, as they are in work.

75. **Simple textures on big surfaces, for depth (2026-12-09).** The user, on a RIMEWELL picture where the snow is one
    flat colour: "like the snow floor and other stuf should have simple texutes right? maybe evne some walls like most
    object dent really need any but like maybe some noice or brush stroke texures or something idk that make it look to
    have more depth?"
    - **Ground, every type:** a simple pattern (DIRECTION_LOG 73). Snow is not one flat colour: soft drift shading,
      wind streaks, a slightly darker hollow tone, a broad light-to-shade variation across metres.
    - **Big built surfaces too:** walls, fences' boards, roofs, big panels, concrete and decks get a subtle brush-stroke
      or noise grain and a broad tone variation (and a little grime toward the foot), per paint, from data.
    - **Small objects stay flat** ("most object dent really need any"): props, vehicles, weapons, characters.
    - Procedural in the shader, in the ink-and-cel style: strokes and tone steps, not photo textures. The user picks
      the strength from a comparison sheet (off, subtle, stronger).

76. **Realistic shapes for the hull and for buildings (2026-12-09).** The user: "and the hull of the crashed ship and
    bulidings in general should have more realistic shapes now right? the current hulle just looks like along candybar".
    - **HULLFALL's ship is a designed ship, not an extruded bar.** It has a recognisable silhouette before it broke:
      a bow that tapers, a wider midbody with cargo holds, a neck or waist, an engine block with nozzles and the drive
      fin, a bridge or superstructure, keel and ribs, hatches, docking collars. The sections on the ground are the
      pieces of that ship: each a different part, with a different cross-section, size and attitude, broken where a
      ship would break. The user sees the ship's shape in pictures before the interiors are refitted to it.
    - **Buildings are not plain boxes.** Footprints vary (L, T, U, a main block with annexes and lean-tos, setbacks);
      roofs have a type (pitched, hipped, mono-pitch, flat with a parapet and plant, sawtooth for works halls) with
      eaves and overhangs; walls have a plinth, bays, recessed doors, sills and lintels, porches, canopies, loading
      docks, external stairs, chimneys, downpipes. Storeys read from outside. A row of buildings varies in height,
      depth and roof. This holds for map buildings and for the kit's `building_shell`.
    - **The ship's first mock, answered (2026-12-09)** (`art/mocks/capture/hullfall/ship_mock/`,
      `design/maps/colony_wreck/SHIP.md`): **bulkier and more shaped** (a shorter neck and tank section, a deep keel
      and wide shoulders at the holds, cross-sections that change along each part, ribs and hard points on the
      sides, bigger bells); the pieces lie **turned off the line, with the thrown pieces** (the neck in the Furrow,
      the tanks, a lift pod); the colours stay (hull white, slate, the orange band) **with more wear** (scorch, soot,
      scraped paint).

77. **The pictures of 2026-12-10, answered.**
    - **HULLFALL's ship, round 2 approved; the refit starts** (`art/mocks/capture/hullfall/ship_mock/`): the wreck's
      collision and interiors are rebuilt around the shaped pieces, with the scar's stronger S and wider gouges
      following the turned hulls, ragged torn ends (open decks, hanging plate) and no slab ramps. The side profile
      stays as it is (no hump, no dropped hold).
    - **Ground textures: STRONG is the default**, not subtle (`art/mocks/capture/ground_look/sheet.png`). The user:
      "strong and denser 3D grass, can also have varios highets and maybe some weed right? like tall grass, we already
      had a sytsem for the tree foilage and bushes that kinda looked good". So the 3D ground cover gets denser, with
      blades of several heights, tall grass clumps and weeds, built the way the trees' foliage and the bushes are
      (that look is liked). The cover stays art only (no collision, not in shadows), so tall grass is kept short of
      hiding a crouched player (the coordinator's note, not the user's words).
    - **`building_shell` approved** (KR-097, `art/mocks/kit/requests/batch_13/`): out of draft. SKYFOOT's Spindle and
      HULLFALL's yards move onto it.
    - **The `rock_bare` outcrop approved** (`art/mocks/kit/requests/batch_12/outcrop_strip.png`): SKYFOOT places its
      outcrops K1-K5 with it.

78. **2026-12-21: the white frame, the robot enemies rebuilt, frames updated.** The user, with a picture of a white
    robot on a harbour quay (bone white, orange stripes, an olive field pack, teal lights): "rebuild the robot enemys
    give them animations and update our frames and make this white frame".
    - **The white frame is built** (my reading: frame A, the android, of item 24, in the picture's colours): model
      `a1`, frame id `android`, the working name ANDROID (the user has not named it). STANDARD's numbers, no passive
      and no ultimate until the user gives it some.
    - **HOUND and SKITTER are rebuilt in Blender** (`assets/machines/build_machines.py`, the same designs of item 52
      at more detail) and move by themselves on top of the gait (breathing, the head's tells, the coil and the
      lunge, a flinch, the pod's kick, a flipped SKITTER on its back): `machines.ron` `motion`.
    - **"Update our frames" is open**: asked back what should change on REARVIEW, WORKFRAME and SCRAP CLAW. The
      approved frames are not rebuilt on a guess.

79. **2026-12-21, on the first white frame: frames at the uplink pod's quality.** The user: "i wnt the frames to be
    the same quality like the uplink pod also the white on doesnt look like the ref".
    - **The standard for player frames is the Lisle uplink pod's** (`assets/props/house_pods`, the LISLE 04 shard on
      Berth 1): smooth curved shells, a painted glossy finish with real light on it (base colour, roughness and
      metal maps; chips, dust), not boxes in flat palette colours. This replaces the flat frame look of item 52 for
      every frame that is rebuilt to it (`frame_look.ron` `models` lists the ones still flat).
    - **The white frame is rebuilt to the picture** (`frame_a1.py`): slim, a low round helmet over a black glass
      visor, orange ear pucks, round shoulder caps with a teal dot, dark exposed joints, an orange knee disc, a
      dark strut down the calf, white trainers on orange soles, a big soft olive pack with tan straps. The bold
      orange stripes of the first build are gone (the picture has only small orange marks).
    - REARVIEW, WORKFRAME and SCRAP CLAW follow once the user has seen the white frame at this standard.

80. **2026-12-21, the white frame again: a copy, not an impression.** The user sent the harbour picture once more: "the
    white robot should look identical too this one". The picture is the model sheet for A1 (`assets/characters/robots/
    a1/reference.png` is its robot, enlarged): full-face helmet with a tall wrapping visor and a dark underside behind
    the ear, faceted ivory plates over dark joints, big knee discs, a grey strut on the left calf only, trainers on an
    orange band and dark tread, the tall olive pack with two teal light lines, the worn orange thigh mark. Changes to
    A1 are judged side by side with it (`render_reference.py`). The front is not in the picture and is ours.

81. **2026-12-22, the white frame: more detail everywhere, a real backpack.** The user on item 80's model: "still seems
    low detail, and backpack looks awfull", "the shapes also seem too simple and no textures?". The standard for a
    frame is now: a relief (normal) map and painted panel lines, fasteners, stencils, scratches and inked creases;
    raised second plates, pockets with slats, pistons and hoses in the joints; cloth with stitching, piping, zips,
    folds and real buckles. REARVIEW, WORKFRAME and SCRAP CLAW go to the same standard next.

82. **2026-12-22, the white frame becomes the default, and looks imposing.** The user: "his shoulders should be more
    square and not lowerd, so he looks imposing", "his head is to round should be more angular", the gray piece hanging
    behind the pelvis "is nottg on the ref image that is just a part of the inner leg", "higher the knees this will be
    the new default and we will then remove the others", both lower legs without the white piece at the back, "the feet
    look like battleships", "the robot should feel intense". So: ANDROID is to be the default frame; REARVIEW,
    WORKFRAME and SCRAP CLAW get no more work and are removed once the user is happy with ANDROID (this replaces item
    81's last sentence). Nothing is removed yet.
    Later the same day: "the face can narrow to the front the face looks like to bulbous": the helmet now tapers from
    the ears to a slim visor and chin.
    And then, on that version: "yes wiht the narrower face, and should we restyle the others to fit the new style and be
    like upgraded versions of the default in some way". So ANDROID is approved as the default (`showcase.ron` already makes
    it so, for bots too), and REARVIEW, WORKFRAME and SCRAP CLAW are **not** removed: they get restyled as upgraded versions
    of the white robot. Pictures first; their names and what each is better at are the user's to decide.
    On the pictures (`art/briefs/player_robots/_P_upgrades.jpg`): "i like the designs not the claw one becasue it cant hold
    stuff", and of the two WORKFRAMEs "i like b more" (the bigger, orange one). So REARVIEW and WORKFRAME B get modelled, no
    CLAW. **Every frame gets the same big port on its back**: "i need designs that fit all so maybe have a big universal port
    on the back? with differetn collors and styls because i quite like the contrast of the green back"; it takes a backpack or a
    data module. Pictures of the port and the packs come before any pack is modelled.
    REARVIEW and WORKFRAME are modelled on ANDROID's body with that port (`frame_kin.py`), and six packs are drawn
    (`art/briefs/player_robots/_P_packs.jpg`); the user: "yes the backbaks look good". Packs 1, 2 and 3 (field backpack, medium and
    large data module) are modelled first (`assets/characters/packs/`); 4, 5 and 6 follow. ANDROID has the bare port too, and
    the worn backpack plugs into it as a part of its own (`pack_look.ron`: modes without backpacks show each frame's usual
    pack; a raid shows the one worn, or the bare port). Both frames stay hidden by `showcase.ron` (item 84).

83. **2026-12-22, the shield becomes one liquid-fuelled shield (replaces items 41 and 51, and the per-part arcs of 17).**
    The user: "i want to rework the shielding it is to complex lets just make a dune inspired shield, that is powered by a
    liquid feul source the robots will have their tanks in the arms", vials refill it, it "should stops working when
    empty", "4 different vails color and presuare able vessels and same for the place in the robots arm", and "just use hit
    indications when we hit the shields with a bullet like in apex".
    - **One shield round the whole body.** Every hit burns fuel; it never comes back by itself; an empty tank is no shield.
    - **Four grades** of robot and vial (white, blue, violet, gold). A robot upgraded to a higher grade holds more
      pressure: a denser vial needs one; a thinner vial fills it only part of the way. The denser the vial, the more it looks like a pressure vessel.
    - **Vials are capped test tubes** with round ends ("like testtupe looking vails wiht caps"; the first ones looked "to
      pointy"), and a bit longer than the first ones. They have the white frame's paint and quality.
    - **No tank in the arm** ("lets just remove the inside bot tank and just add a infile port"): the forearm has a small
      infill port, heavier with the grade, and the level shows on the HUD only. (Built and dropped first: a tank behind a
      hatch in the forearm.)
    - **The refuel is animated** ("can you make a refuel animation then?"): the gun goes away, the left forearm comes up, the
      right hand jabs the vial straight into the port, thumb on top (no twist), it drains while the HUD level rises. Other players see it too.
    - **A hit shows in the shield's colour** at the spot and on the hit marker; the hit that empties it shatters it.
    - Mine, not the user's: the fuel left is only told to its owner; the sizes 40 / 60 / 80 / 100 (the old torso arcs, so
      body shots take as many rounds as before); no worn armor plates.

84. **2026-12-22, the UI goes premium, and only the finished things show.** The user: the UI "doesnt feel like the ui of
    a premium game but like that of a flash game", "lets just show the white frame for now and the harbour map and lets
    upgrade everything to a possible point one by one". This replaces the ink-and-cel menus of items 48, 54 and 61-67,
    one screen at a time (screens not rebuilt yet keep the old look).
    - **What shows** is `showcase.ron`: HARBOUR FRONT and the white frame; everything else is hidden, not deleted.
      The gun range stays for testing the guns (our reading, not the user's words).
    - **The menu is split** "by the extraction shoot and the other casual gamemode": Extraction on the left, Casual
      (team deathmatch, free-for-all) on the right, each a full-screen picture of the game, cut by the wordmark's slash.
      One accent, the white frame's orange; no outlines, cards or hard drops. Approved from the mockups
      (`art/mocks/ui_premium`): "this look great".
    - **Quests** get a tab in Extraction, and "is also how we will do seasonal passes and lore drop". The mockup is
      approved ("looks great"); its steps and story text are drafts.
    - **A raid from the menu** is one life with loot, the map's drops and extracts, bots and machines (`raid.ron`
      `setup`), by sides so friends stand together. All of its numbers are placeholders.

84. **2026-12-22, a full rework of the guns, the sights and the scope view.** The user, with a photo through a real rifle
    scope and a picture of a worn 2x sight: the guns "overall dont fit the vissual fidality i am aiming for", scopes
    "in general should more look like this", and "the funs and optics just need a full rework".
    - **Guns** get modelled small parts (screws, clamps, ribs), engraved and printed markings, and baked surfaces with
      wear on the edges, scratches and dirt (`assets/weapons/gunlib`). Same size, sockets and hold as before.
    - **The holo keeps its frame** ("the frame doesnt need to be tiinner the reticle just doesnt look like they do
      irl"). Its mark is a fine glowing red ring with a tiny dot, drawn at infinity like a real one's.
    - **Magnified scopes** show the world and the gun out of focus round a soft dark eyepiece, with a sharp zoomed view
      and a fine ruled reticle in it. This replaces item 8d's plain thin cross. The thermal keeps its screen.
    - A sight's small display shows charge or zoom, never rounds (the hard rule on ammo counters stands).
    - One gun (the MAKO) and one sight (the holo) are done first, for the user to judge.

85. **2026-12-22, the machine enemies redone at the white frame's level.** The user: "introduce the robots but those need
    a redisgn and upgrade also right?"
    - **Enemies don't share the player's look.** The user, on a first HOUND in the white frame's ivory and orange: "it
      doesnt need to be in the same style like the white frame just level of quality, doesnt realy make sense for the
      enemys to have the same style like the player right?" So the machines are port machinery: blackened, rusting steel on
      most of the body, worn crane yellow on the outer plates only, hazard stripes. No ivory, no orange knee discs. The
      harbour boss and his dockers belong to the same family (shown to the user, not approved yet).
    - **The HOUND** (`assets/machines/hound_shapes.py`): a deep black hull with welded straps and a bull bar, square yellow
      shoulder caps, a bare waist with a winch and a slung chain on its right side, a caged light over a jaw like a
      demolition shear, thick rams, clawed feet that stand flat. Its red-orange battery cells are the weak spot. Hit boxes,
      sizes and movement are unchanged.
    - **The SKITTER** (`assets/machines/skitter_shapes.py`): a small harbour mine on six legs. A riveted black drum with
      yellow plates, contact horns with red-orange caps, a caged lamp and two steel pincers in front, the charge under it, and
      its state light in a ring round the middle.
    - **The state light** wraps round the face and repeats on both shoulders, the back and the tail (our reading of the
      quests' need to read its state from far away).
86. **2026-12-22, every other sight and gun at the MAKO's level.** The user on item 84's first gun: "so the other scopes
    also need work right? tyhe gune looks good". So the MAKO's finish is approved and goes on everything:
    - **Sights.** All eight others are remodelled with real small parts. The 1-3x gets its own model: a worn khaki housing
      with a knurled ring, a throw lever and a zoom bar, seen round the aimed view, and a lit ring with four ticks round a
      dot. The 3x shows its housing the same way. The red dot and the pistol dot are tiny soft-glowing dots.
    - **Guns.** WARDEN, HERON, HORNET, BISON, LANTERNFISH, WALRUS, MASTIFF and WREN keep their shapes,
      colours, sizes and hold. They get real screws, clamps and cables, engraved and printed marks, and worn surfaces.
    - **Every gun has an animal mark and a maker** (ours, not the user's words): Northlight Ordnance, Vesper Arms, Granite
      Arms Co., Trench Labs, Tusk Ordnance, Ironhound, Songbird. The stocks, grips, muzzles and tactical parts match.
    - The user has not commented on the holo and the scope view in motion yet.
87. **2026-12-22, the link spike, and robots throw from the palm.** The user: "the way we throw should be chanced right?
    als the throwing knife make no sense could we model something else that would fit the lore?" Of the ideas shown
    (`art/mocks/throw_ideas/`) the user picked the first: "link spike works, but should only be themp". Read as: what the
    spike does to an enemy's link is temporary (the user may still correct this reading).
    - The link spike (`assets/weapons/link_spike/`) replaces the throwing knife. A hit that gets past the shield
      disrupts the enemy's link for a moment: 1.5 s thrown, 2.5 s stabbed. Proposed numbers, in `throwables.ron`.
    - The throw is the palm launch, the recommended one of the two shown: the thing hovers on a magnet before the open
      palm and is fired from there. The user has not picked between the two yet, so it can still change.
    - **Aiming.** The user: "is a less janky and smooter to aim and get distance you want? it should look like a robot making
      calculations maybe draw on the floor and show some math", "like how on show they do those "live calcutions
      animations" on discovery". You look at a spot and the throw is worked out to end there. The user on the first clip:
      "looks great", with a light shader or tint "like frame has less processiong power for vissuals", and "like the
      screen is being used as a sketch paper"; on the sketch-paper clip: "i like the aim".
    - **Decided 2026-12-23:** every robot gets this aiming; seeing where a throw goes after a wall bounce is REARVIEW's
      own upgrade ("this could maybe be a upgrade to the rearview bot?"; the user picked "A", only the wall bounces).
88. **2026-12-22, hitboxes the same as the models, and RAIN out.** The user: "could we make sure the hitboxes are the same
    like the models themself? and remove the rain model form the game and use the dockers for bots when bots are added but
    let them use whatever gun like now".
    - The boxes hang on the robot's bones, so they follow it crouched, sliding, running, aiming and leaning.
    - RAIN is gone from the game. The white robot takes her place wherever she was the stand-in, and bots wear the
      dockers (`game/DESIGN_DELTAS.md` 122 and 114).
89. **2026-12-22, the LOOT SCANNER.** The user: "instead always having to use the same kinda boxes and cabins so the player
    know what to loot we could have a scanner, that pings wiche drawer can be looted this run, that highlights the loose loot
    etc when you enter new area you press it and then it show everything in a range, for now we can jsut when you get near
    show the interact button but later we can add real open animations". Shown a picture and the plan: "yes looks great".
    - **A key press** sends a white ring over floor and walls. What can be opened this run glows amber, loose loot glows
      white, for a few seconds. Never players.
    - **It replaces "lootable means slightly open"** (item 18; our reading of the user's yes): maps may use any furniture,
      and it stands shut. Which of it can be opened changes each run. Near something lootable the F prompt shows without a
      scan.
    - Loose loot no longer spins and glows by itself in a raid.
    - Our numbers, not the user's: 15 m, a 6 s glow, 10 s between scans, heard within 20 m, key Z.
    - Raids first; the battle royale stays as it is. Later: real opening animations, and a REARVIEW upgrade that keeps the
      scanner always on (the user's idea).
90. **2026-12-23, a fixed 2x sight, and the thermal.** The user, asked whether more scopes are needed: "yes fixed 2x and can
    you show how the termal looks right now".
    - **The 2x** is a short olive scope with its own reticle: heavy posts from the sides and below, fine at the ends, and
      a small lit chevron. It sits between the red dots and the 3x prism.
    - **The thermal** gets a darker background, so bodies stand out more, and the minimap goes away while aiming through
      it. Both are the coordinator's pick after that picture, not the user's words; the user can still turn them back.

92. **2026-12-23, REARVIEW and WORKFRAME can be picked.** The user, asked whether players may choose them yet: "ys let tehm".
    Both are in `showcase.ron` beside the white robot, which stays the default and comes first. The other frames stay
    hidden (item 84).
93. **2026-12-23, spare shields, slower raid refuels, and repairs that wear.** The user, on the plan
    (https://claude.ai/artifact/1YpxoR2mxnHoERao3stDzE): "maybe better repairablity like when you use repair kit you max healty
    drops but with the upgrades it drops less" / "yes the extra shield make it so a little cooldown and have to switch
    manually but like still pretty fast but like not when shooting but possible whill running, repairing and refulling in not
    possible when running and refule can like take 5sec or so" / "yes deathmatch stay the same like now".
    - **Up to three shields**, one on at a time. A key turns on the next one with fuel in it; none comes on by itself. It
      works at a run, not while shooting, and has a short cooldown.
    - **A refuel takes about 5 seconds**; running breaks it off, as it does a repair.
    - **A repair lowers the most a part can hold.** Durability upgrades make that less; they add no health. A new raid
      starts whole.
    - **Raids and the campaign only** (the campaign is our reading). Deathmatch, the range and the battle royale stay as
      they were.
    - Ours, to tune: 1 s to switch, 3 s cooldown, CAPS LOCK as the key, a spare takes a shield port of grade I or II.
