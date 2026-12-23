# How ARC Raiders and Escape from Tarkov lay out their maps (research, 2026-12-23)

For the LANDFALL and HULLFALL rebuilds. We take **principles and numbers** only; no layout, name or place is copied.

Where the numbers come from:
- **ARC Raiders:** [raider-tools.app maps](https://raider-tools.app/maps/) and [map sizes](https://raider-tools.app/map-sizes/), game data 2.11 (credit:
  raider-tools.app, CC BY-NC 4.0). "Loot spots" are every place something *can* be searched, plants included; not all are filled in one raid.
- **Tarkov:** the open [tarkov.dev](https://tarkov.dev/api) map data: bounds, player spawns, extracts, containers. "Drawn" is the size of the map picture.
- Which places are busy: guides ([Dam](https://blazingboost.com/arc-raiders/dam-battlegrounds-map-guide), [all ARC maps](https://allthings.how/arc-raiders-maps-unlocks-timers-events-and-best-loot-spots),
  [Customs](https://www.esports.net/news/escape-from-tarkov/escape-from-tarkov-customs-map-guide/), [Shoreline](https://tarkovforge.com/map-guide/shoreline), [Woods](https://games.gg/escape-from-tarkov/guides/escape-from-tarkov-woods-map-every-extract-boss-and-transit/)). These are opinions, not data.

## The numbers

| ARC Raiders | Playable | Named spots | Typical gap to the next | 50 m squares with nothing to search | Height of loot, low to high* | Player spawns |
|---|---|---|---|---|---|---|
| Spaceport | 1.47 km2 | 107 | 49 m | 10% | 44 m | 21 |
| Dam Battlegrounds | 1.33 km2 | 90 | 40 m | 13% | 104 m | 23 |
| Pendola Pass | 0.89 km2 | 52 | 68 m | 37% | 82 m | 21 |
| The Blue Gate | 0.76 km2 | 50 | 40 m | 7% | 144 m | 21 |
| Riven Tides | 0.58 km2 | 45 | 33 m | 16% | 52 m | 15 |
| Buried City | 0.55 km2 | 81 | 33 m | 5% | 59 m | 21 |

*without the lowest and highest 2%. It includes tunnels.

| Tarkov | Drawn | Raid | Players | Named places, typical gap | Containers | Spawns in the outer third | Typical spawn to a player extract** |
|---|---|---|---|---|---|---|---|
| Customs | 1071 x 541 m | 35 min | 10-12 | 24, 67 m | 551 | 62% | 280-700 m |
| Woods | 1407 x 1356 m | 35 min | 10-14 | 16, 159 m | 428 | 83% | 650-990 m |
| Shoreline | 1560 x 1033 m | 45 min | 10-14 | 20, 140 m | 756 | 86% | 710-990 m |
| Lighthouse | 1060 x 1723 m | 40 min | 10-12 | 22, 107 m | 533 | 69% | 420-780 m |

**per extract, the median over all spawn points. The game then picks which extracts you may use, which this does not show.

## What they do

1. **Several magnets, never one.** The Dam map marks 3 richest areas and 3 dense ones, about 250-450 m apart, so a squad can hear the next fight and
   choose. Tarkov's Shoreline is the opposite: one resort holds the best loot, and the rest is travel.
2. **Busy means rich, enclosed and on the way.** The hot places are big buildings with several floors, many entrances and locked rooms, standing
   where the routes cross. Quiet places are off the route, small, and give steady modest loot (the swamp outpost and the edge flats on the Dam).
3. **The land between is never empty.** On most ARC maps only 5-16% of 50 m squares hold nothing to search. The richest tenth of the squares holds
   37-50% of the spots; the rest is spread thin everywhere. The snow map is the exception (37% empty, 64% in the richest tenth).
4. **What fills the outskirts** is small things with a reason to be there:
   - ARC: field depots, raider camps, ruined houses, pump houses, water towers, pylons, bunkers, wrecks, fallen machines, crash sites, dig spots, plants
     to pick, radio masts.
   - Tarkov: villages, cabins, camps, checkpoints, bus stops, convoys, a crash site, a radio tower, a power station, boats, farms, plus stashes
     hidden in the ground (Woods has 45, Customs 56 buried barrels alone).
5. **Relief does the work of walls.** Ridges, cuttings and embankments break the long views, and hills look down on the magnets. ARC's maps use
   50-140 m of height, with tunnels under and towers over the same ground.
6. **Players start round the edge and meet inward.** ARC has 21-23 starts on the full-size maps, nearly all on the rim. In Tarkov 62-93% are in the outer third.
7. **Ways out are part of the fight.** ARC: 8 on the big maps, 4 open lifts plus 4 hatches that need a key, inside the map rather than on its edge.
   Tarkov: about 5-12 for players, on the edges, many with a condition (a flare, a fee, a switch, a partner).
8. **Quiet does not mean safe.** Open ground is crossed under a view (a rock, a tower, a ridge) and machines or scavs patrol it.

Not found: any statement by either studio on how they fill outskirts, and how many players share an ARC raid (sources disagree).

## Our targets, from this

| | Target |
|---|---|
| Playable area | 1.2-1.5 km2 |
| Hot places | 3-4, 250-450 m apart, each with several floors and at least 4 ways in |
| Middle places | 6-9 |
| Small named spots | 50 or more; one every 40-70 m of walking |
| 50 m squares with nothing to search, cover or read | under 10%; never two side by side |
| Loot | the richest tenth of the land holds about 40% of it |
| Relief | at least 50 m, plus an underground route |
| Starts | 16 or more on the rim, none in sight of another |
| Extracts | 8: half always open, half with a condition; some well inside the map |
