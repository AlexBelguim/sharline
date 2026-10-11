"""Temporary site fencing, placed panel by panel: welded mesh panels standing in concrete or rubber feet, each foot
shared by two panels and clamped, with the slight zig-zag, gaps and blown-over panels of a real site, and blue tarp
screening on the runs that face the homes and the yard. Design frame metres. Pure data: returns placement rows.
"""
import math
import random

PITCH = 3.6

# (name, start, end, foot, tarp share, torn share, gaps: list of stations (m) where a panel lies blown over)
RUNS = [
    ('south_behind_homes', (310.0, 735.4), (409.6, 735.4), 'concrete', .85, .2, [52.0]),
    ('south_behind_park', (409.6, 735.4), (431.2, 735.4), 'rubber', 0.0, 0.0, []),
    ('south_east', (452.0, 735.4), (480.0, 735.4), 'concrete', .3, .3, []),
    ('west', (310.0, 735.4), (310.0, 905.4), 'concrete', .35, .25, [64.0]),
    ('east', (480.0, 735.4), (480.0, 905.4), 'rubber', .2, .3, [100.0]),
    ('north', (310.0, 905.4), (480.0, 905.4), 'concrete', .15, .4, [30.0, 121.0]),
    ('road_west_a', (443.4, 737.0), (443.4, 811.0), 'concrete', 0.0, 0.0, []),
    ('road_east_a', (450.6, 746.6), (450.6, 811.0), 'rubber', 0.0, 0.0, []),
    ('road_west_b', (443.4, 833.0), (443.4, 845.0), 'concrete', 0.0, 0.0, []),
    ('road_east_b', (450.6, 833.0), (450.6, 845.0), 'rubber', 0.0, 0.0, []),
]
# Site gates: swung-open panels either side of the entrance from the park side and at the road.
GATES = [((432.0, 735.6), 118), ((443.0, 735.9), 62)]


def run_rows(name, a, b, foot, tarp_share, torn_share, gaps, seed):
    rng = random.Random(seed)
    ax, ay = a
    bx, by = b
    length = math.hypot(bx - ax, by - ay)
    n = max(1, round(length / PITCH))
    ux, uy = (bx - ax) / length, (by - ay) / length
    px, py = -uy, ux
    step = length / n
    joints = []
    offset = 0.0
    for k in range(n + 1):
        if 0 < k < n:
            offset = max(-.09, min(.09, offset * .4 + rng.uniform(-.07, .07)))
        else:
            offset = 0.0
        joints.append((ax + ux * step * k + px * offset, ay + uy * step * k + py * offset))
    rows = []
    first = joints[0]
    yaw0 = math.degrees(math.atan2(joints[1][1] - first[1], joints[1][0] - first[0]))
    rows.append(('site_fence_foot', first[0], first[1], 0, yaw0, name))
    for k in range(n):
        p, q = joints[k], joints[k + 1]
        station = step * (k + .5)
        cx, cy = (p[0] + q[0]) / 2, (p[1] + q[1]) / 2
        yaw = math.degrees(math.atan2(q[1] - p[1], q[0] - p[0]))
        if any(abs(station - g) < step / 2 for g in gaps):
            # The panel blew over into the site; its foot stays for the next panel.
            rows.append(('site_fence_panel_down', cx + px * 2.6 - ux * .4, cy + py * 2.6 - uy * .4, 0, yaw + rng.uniform(-14, 14), name))
            rows.append(('site_fence_foot', q[0], q[1], 0, yaw, name))
            continue
        r = rng.random()
        if r < tarp_share * (1 - torn_share):
            pid = 'site_fence_bay_tarp'
        elif r < tarp_share:
            pid = 'site_fence_bay_tarp_torn'
        else:
            pid = 'site_fence_bay' if foot == 'concrete' else 'site_fence_bay_rubber'
        rows.append((pid, cx, cy, 0, yaw, name))
    return rows


def placements():
    rows = []
    for i, (name, a, b, foot, tarp, torn, gaps) in enumerate(RUNS):
        rows.extend(run_rows(name, a, b, foot, tarp, torn, gaps, 1000 + i))
    for (x, y), yaw in GATES:
        rows.append(('site_fence_bay_rubber', x + math.cos(math.radians(yaw)) * 1.8, y + math.sin(math.radians(yaw)) * 1.8, 0, yaw, 'gate'))
    return rows
