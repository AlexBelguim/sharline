# Round 5 guns: roster, attachment families, gear tiers (2026-10-11)

The user asked for:
- a Vector-style SMG in our style;
- a shotgun;
- silencers;
- more attachments per gun type, where some types fit several guns but not all;
- removing the front shield ("it makes no sense");
- top gear that matters: "the current stats on the gun parts feel like low-end gear; top gear should make the AR
  practically a laser";
- a working thermal sight;
- "what else to start out": we add a DMR.

All designs are **original**. No real brand names, no real gun names and no copies of real or game gun shapes. A
"Vector-style" SMG means the idea: a compact boxy SMG with a low, in-line bore, a tall vertical magazine well under
the grip and a short upper. It does not mean the shape of any real product.

This file is the contract between the art agent (models and sounds) and the code agent (data, mechanics and UI).
The ids, socket prefixes and families below are fixed. The numbers are starting points; the code agent tunes them
with tests.

## Roster

| id | name | class | key traits | prefix (WEAPON_MODULAR_SPEC) |
|---|---|---|---|---|
| ar7_mako | AR-7 Mako | assault rifle | as now | MAKO |
| vk50_warden | VK-50 Warden | bolt sniper | as now | WARDEN |
| **hx9_hornet** | **HX-9 Hornet** | SMG (new, shown) | ~1100 RPM, low recoil through its in-line design, short range (steep falloff after ~18 m), 30-round mag, fast ADS. Replaces the hidden Skink in the loadout (the Skink stays hidden). | HORNET |
| **bk12_bison** | **BK-12 Bison** | pump shotgun (new) | 12 gauge, 8 pellets in a cone, about 1.2 s per pump, a 6-shell tube, reloaded shell by shell (each reload press loads shells until full or interrupted), lethal at 0–8 m, poor past 15 m | BISON |
| **dm4_heron** | **DM-4 Heron** | DMR (new, semi-auto) | about 300 RPM cap, between the Mako and the Warden: two body shots kill a bare target to ~40 m, a 10-round mag, strong vertical kick per shot | HERON |
| gl6_bullfrog | GL-6 Bullfrog | launcher (variant only) | as now | GL6 |

## Attachment families

**Calibers:** 556 (Mako, Heron), 9mm (Hornet), 12g (Bison), 338 (Warden).

| category | family | fits | items (T1 / T2 / T3 where tiered) |
|---|---|---|---|
| optic | rail optics | all rail guns | red dot, holo, projector, 3×, 1–3×. The Bison takes the red dot and holo only; the Hornet the red dot, holo, projector and 1–3× |
| optic | long optics | Warden, Heron | 6–12× (Warden), 4× DMR scope (new, Heron), **thermal (Warden, Heron), which must actually work** |
| muzzle | suppressors (new category) | per caliber: `supp_556` (Mako, Heron), `supp_9mm` (Hornet), `supp_12g` (Bison), `supp_338` (Warden) | one each |
| muzzle | compensators | `comp_556_t1/t2/t3` (Mako, Heron), `comp_9mm_t1/t2/t3` (Hornet) | tiered |
| muzzle | chokes | `choke_tight`, `choke_wide` (Bison) | — |
| stock | tube stocks: **shared** | Mako, Hornet, Bison | `stock_tube_t1/t2/t3` |
| stock | gun-specific | Mako precision and light (existing), Warden standard and folding (existing), Heron `heron_stock_std` / `heron_stock_cheek` | — |
| under | rail grips: **shared** | Mako, Hornet, Bison, Heron | `grip_t1` / `grip_t2` / `grip_t3`. The existing brace, angled and stub grips are re-tiered or renamed into these. |
| under | gun-specific | UGL-40 (Mako only), bipod (Warden, Heron) | — |
| side | side rail | Mako, Warden, Hornet, Bison, Heron | laser, flashlight |
| mag | per gun | per gun | standard, extended, drum or tube where it makes sense |
| ~~shield~~ | **removed** | | `shield_front` is gone (the data and the loadout UI) |

## Gear tiers

**The rule:** T1 is a small step, T2 is clear and T3 is dramatic, at a higher point cost (the loadout points of
DESIGN_DELTAS / rules.ron). A full T3 Mako (T3 stock, grip and compensator) should be close to a laser at mid range:
about −55 to −65 % total vertical and horizontal recoil, with tighter moving spread.

Every bonus has a weight: ADS time, move speed or sway. Combined, a T3 build should not fit the points together with
T4 armour and the best ammo, so a player picks.

**Starting numbers** (the code agent tunes them):

| item | effect | ADS | points |
|---|---|---|---|
| stock T1 | −8 % vertical | | 0 |
| stock T2 | −18 % vertical | +3 % | 1 |
| stock T3 | −35 % vertical | +6 % | 2 |
| grip T1 | −8 % horizontal | | 0 |
| grip T2 | −18 % horizontal | +3 % | 1 |
| grip T3 | −35 % horizontal | +6 % | 2 |
| compensator T1 | −5 % both | | 0 |
| compensator T2 | −10 % both | | 1 |
| compensator T3 | −18 % both | louder, bigger flash | 2 |

**Suppressor:**
- no muzzle flash;
- quieter (about −12 dB, and heard at half the distance);
- a dimmer tracer;
- a slight cost: −3 % damage, or a little more ADS time.

It does not remove the hit sound or the kill feed.

## Thermal sight
Scoped through the thermal optic:
- the world renders in a cold monochrome (dark blue to grey);
- living players and bots glow hot white to yellow;
- the halo and the smoke do not block the heat read the way they block vision. The code agent decides how smoke
  interacts; document it.

## Art deliverables (art agent)
- **Guns:** Hornet, Bison and Heron as modular guns per `art/WEAPON_MODULAR_SPEC.md`:
  - root at the grip, muzzle −Y, the shooter's right −X;
  - sockets `<PREFIX>_SOCKET_Mag / Optic / Stock / Muzzle / Under / Side / LeftHand`;
  - moving nodes: trigger, bolt or charging handle, the Bison's pump and loading gate.
- **Attachments:** every attachment above as its own glb, origin at its mount; tier looks read at a glance (T3
  chunkier and more machined).
- Each gun's view-model sizing, matching the existing ones.
- **Sounds** (local MiniMax H3, turbo LoRAs only):
  - shots for each new gun, plus a suppressed variant per caliber;
  - Bison pump and shell insert;
  - Hornet and Heron bolt and charging handle.

## Code deliverables (code agent)
- **Data:** `weapons.ron`, `attachments.ron` and `ammo.ron` (shotgun shells; 9mm, 556 and 338 ammo types where the
  ammo system needs them).
- **Sim:**
  - pellets: N deterministic pellet directions from the shot seed, per-pellet damage, falloff;
  - host claim validation per pellet;
  - shell-by-shell reload;
  - pump cycling;
  - DMR semi-auto;
  - the suppressor's effects.
- **Net:** a protocol bump.
- **UI:**
  - the loadout picks the new guns and the attachment categories (muzzle is new) with their points;
  - the popover shows every effect;
  - the shield is gone.
- **Thermal rendering.**
- **Bots** can use the new guns.
- **Tests** for the pellets, the tiers and points, the families and fit rules, the suppressor, the thermal on/off,
  and the protocol.

## Sidearms (added 2026-10-11, the sidearm slot; a code agent wires them later)

All original designs. "Hand cannon" and "light fast pistol" are gameplay roles, not the shape or name of any real
pistol. The ids and prefixes are fixed; the numbers are starting points.

| id | name | class | key traits | prefix |
|---|---|---|---|---|
| **hc50_mastiff** | **HC-50 Mastiff** | hand cannon | big calibre (.50), heavy and slow, hard kick, 7-round magazine (9 extended), exposed hammer | MASTIFF |
| **fp57_wren** | **FP-57 Wren** | light pistol | fast firing, high capacity (20, 30 extended), slim polymer frame, low recoil | WREN |
| **knife_throw** | throwing knife | throwable / melee | a slim balanced blade: thrown (it spins end over end), picked up again from the ground; a melee slash if cheap | KNIFE |

**Pistol sockets:** `<PREFIX>_SOCKET_Mag / Optic / Muzzle / Side_R / Side_L / LeftHand`. The Optic socket is a
child of `<PREFIX>_Slide`, so a dot rides the slide. The side rails sit on the dust cover and take the shared laser
and flashlight. Moving nodes: `<PREFIX>_Slide` (travel), `<PREFIX>_Trigger`, and `MASTIFF_Hammer`.

**Pistol attachments:**

| category | id | fits |
|---|---|---|
| optic | `optic_pistol_dot` (pistol-sized open reflex on the slide plate) | Mastiff, Wren |
| muzzle | `supp_50` (Mastiff), `supp_57` (Wren): one suppressor per calibre | per calibre |
| side | `laser`, `flashlight` (existing) | Mastiff, Wren |
| mag | `MASTIFF_mag_7` / `_mag_9`, `WREN_mag_20` / `_mag_30` | per gun |

**Calibres:** 50 (Mastiff) and 57 (Wren) join 556, 9mm, 12g and 338.

**Knife files:** `knife_throw.glb` (held: origin at the grip), `knife_throw_flight.glb` (in flight: origin at the
balance point, spins about glTF X, with an optional translucent spin-blur disc) and `knife_throw_ground.glb` (lying
flat for pick-up, origin on the floor). Held, wind-up and melee view poses: `assets/weapons/knife_throw/poses.json`.

**Sounds** (local MiniMax H3, like the round-5 guns): a shot and a suppressed shot per pistol; the knife's throw and
hit are extras.
