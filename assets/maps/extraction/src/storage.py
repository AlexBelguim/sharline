"""The self-storage site (L3, locked units L4) as procedural architecture, for build_map_data.py (phase B of
../sites/self_storage/PLAN.md; site data in ../sites/self_storage/plan.json).

build(g) is called with the build_map_data module and emits through its shape emitters, so the site lands in the
same static kit (meshes merged per 128 m chunk and material) and collision.json as the rest of the map, as the
treatment plant does (plant.py). The parts are modules that repeat:

- the roll-up door (`door`): a slatted teal curtain (real ridges, the painted storage_curtain atlas) in guides, with
  its bottom rail, handle and lock, at one of the plan's states (closed, locked, half up at 1.35 m, up, looted);
  the ajar doors are the catalog `roller_door_ajar`, which sits in the same opening;
- the storage row (`row`): five of them, 8 x 80 m, two faces of 22 units back to back plus an end unit at each end,
  piers and lintels of beige blockwork, a teal fascia and gutter, a walkable corrugated roof with box vents and
  rooflights, the breezeways through R2 and R4, open units lined and lit, caged ladders at the row ends;
- the two-storey block (`block`): drive-up units outside, corridors of indoor units inside (mesh above the
  partitions), the raised goods-in hall behind the dock, three stairs, the walkway along its west face, the roof
  with its parapet and plant;
- the covered loading bay, the office and reception, the vehicle canopy, the gate with its island and kiosk, the
  palisade with its gates and breaches, and the ground (asphalt, aprons, gravel, lines, decals, weeds).

Heights are relative to the storage yard (the terrain pad, z 3.5). Loot spots and catalog props come back from
loot() and dressing() for the map's placements.
"""
import json
import math
import os

import numpy as np

import plant_kit as K

HERE = os.path.dirname(os.path.abspath(__file__))
PLAN = json.load(open(os.path.join(HERE, "..", "sites", "self_storage", "plan.json"), encoding="utf-8"))
RW = PLAN["rows"]
X0, Y0, X1, Y1 = PLAN["site"]
ROW_Y0, ROW_Y1, ROW_W = RW["y0"], RW["y1"], RW["width"]
PITCH, SIDE_Y0, SIDE_Y1 = RW["pitch"], RW["side_y0"], RW["side_y1"]
SPINE = 3.9                    # the spine wall's face, metres in from a long face (0.2 thick)
DOOR_W, DOOR_H = 2.6, 2.5      # a unit door's opening (the catalog roller_door's)
LINTEL = 2.9                   # piers and lintels stop here; the roof slab sits on them
ROOF = 3.0                     # the row roofs' walkable top
PIER_T = (-0.05, 0.2)          # piers and lintels, metres in from the face line (the catalog door's jambs)
CURT_T = 0.05                  # the curtain's plane
RAISE = dict(closed=0.0, locked=0.0, ajar=0.5, half=1.35, up=2.45, looted=2.45)
UNITS = {u["id"]: u for u in PLAN["units"]}

g = None                       # the build_map_data module (set by build)
Y = 3.5                        # the yard level
PROPS = []                     # catalog props placed by build() (placements instances)
SPOTS = []                     # loot spots added by build()
ROW_FOUND = {}                 # every row unit as built: {id: (state, face, centre s)}
LOCKED_DOORS = {}              # the locked units' moving doors: {unit id: node, key, s, w, z0, top}


def owns(x, y):
    """Whether a layout element at (x, y) lies inside the storage site (build_map_data leaves those out)."""
    return X0 <= x <= X1 and Y0 <= y <= Y1


# ------------------------------------------------------------------ frames and primitives
class Face:
    """An axis-aligned wall face: s along it (absolute x or y), t inward from its line, z absolute."""

    def __init__(self, line, axis, inward):
        self.axis = axis                       # 'y': the face runs along y at x = line; 'x': along x at y = line
        self.line = line
        self.inward = inward                   # +1 or -1 along the other axis
        self.d = np.array([0.0, 1.0]) if axis == "y" else np.array([1.0, 0.0])
        self.n = (np.array([1.0, 0.0]) if axis == "y" else np.array([0.0, 1.0])) * inward

    def pt(self, s, t):
        if self.axis == "y":
            return np.array([self.line + self.inward * t, s])
        return np.array([s, self.line + self.inward * t])

    def rect(self, s0, s1, t0, t1):
        a, b = self.pt(s0, t0), self.pt(s1, t1)
        return min(a[0], b[0]), min(a[1], b[1]), max(a[0], b[0]), max(a[1], b[1])

    def box(self, mat, s0, s1, t0, t1, z0, z1, **kw):
        x0, y0, x1, y1 = self.rect(s0, s1, t0, t1)
        box(mat, x0, y0, z0, x1, y1, z1, **kw)

    def vquad(self, mat, s0, s1, t, z0, z1, uv, out=True):
        """A vertical quad in the plane t, facing out of the wall (-n) or into it; uv for (s0,z0) (s1,z0) (s1,z1)
        (s0,z1)."""
        P = [np.array([*self.pt(s, t), z]) for s, z in ((s0, z0), (s1, z0), (s1, z1), (s0, z1))]
        nrm = np.array([*(-self.n if out else self.n), 0.0])
        quad(mat, P, uv, nrm)


def box(mat, x0, y0, z0, x1, y1, z1, **kw):
    if x1 - x0 < 0.004 or y1 - y0 < 0.004 or z1 - z0 < 0.004:
        return
    g.emit_box(mat, ((x0 + x1) / 2, (y0 + y1) / 2, z0), (x1 - x0, y1 - y0, z1 - z0), 0.0, **kw)


def quad(mat, P, uv, normal):
    """One quad with explicit uv and normal; wound counter-clockwise as seen from the normal's side."""
    P = [np.asarray(p, float) for p in P]
    uv = [tuple(u) for u in uv]
    if np.dot(np.cross(P[1] - P[0], P[3] - P[0]), normal) < 0:
        P = [P[1], P[0], P[3], P[2]]
        uv = [uv[1], uv[0], uv[3], uv[2]]
    g.B.add(mat, np.array(P), [(0, 1, 2, 3)], np.array(uv, float), normals=np.tile(K.unit(normal), (4, 1)))


def hquad(mat, x0, y0, x1, y1, z, up=True, uv_swap=False, rep=None):
    """A horizontal quad over the rect at z facing up (or down), uv in metres / repeat (swap: u along y)."""
    rep = rep or g.mat_uv_scale(mat)
    P = [(x0, y0, z), (x1, y0, z), (x1, y1, z), (x0, y1, z)]
    uv = [((q[1], q[0]) if uv_swap else (q[0], q[1])) for q in P]
    uv = [(a / rep, b / rep) for a, b in uv]
    quad(mat, P, uv, np.array([0.0, 0.0, 1.0 if up else -1.0]))


def seg(mat, a, b, z0, z1, t, **kw):
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    if L < 0.02:
        return
    c = (a + b) / 2
    g.emit_box(mat, (c[0], c[1], z0), (L, t, z1 - z0), math.atan2(b[1] - a[1], b[0] - a[0]), **kw)


def prop(pid, x, y, z, front=None, yaw=None, tilt=None, lootable=False, locked=False, scale=1.0, cid=None):
    """Places a catalog prop (its bottom centre at x, y, z; its front, -Y in the prop, turned to face `front`, or
    `yaw` degrees)."""
    if yaw is None:
        fx, fy = front if front is not None else (0.0, -1.0)
        yaw = math.degrees(math.atan2(fx, -fy))
    n = sum(1 for q in PROPS if q["prop_id"] == pid)
    rec = dict(id=cid or f"storage_{pid}_d{n:02d}", prop_id=pid,
               position=[round(float(x), 3), round(float(y), 3), round(float(z), 3)], yaw_deg=round(float(yaw), 1),
               lootable=lootable, locked=locked)
    if tilt is not None:
        rec["tilt_deg"] = [float(tilt[0]), float(tilt[1])]
    if scale != 1.0:
        rec["scale"] = float(scale)
    PROPS.append(rec)
    return rec


def palette(color, c, size, yaw=0.0):
    K.palette_box(color, c, size, yaw)


# ------------------------------------------------------------------ the roll-up door module
def curtain(F, s0, s1, z_b, z_t, cell, rng, back=False, mat="SCurtain"):
    """The slatted curtain between s0 and s1 from z_b (its bottom rail) up to z_t: one ridge every 0.1 m (each slat
    tilts out toward its top, a small step back to the next), the atlas cell mapped once over a 2.5 m curtain
    whose bottom is at z_b. `back`: a flat back face for a curtain seen from inside a unit."""
    r, c = divmod(cell, 2)
    w = s1 - s0
    h = z_t - z_b
    if h < 0.05:
        return
    n = max(1, int(round(h / 0.1)))
    dh = h / n
    out = 0.014
    for k in range(n):
        za, zc = z_b + dh * k, z_b + dh * (k + 1)
        va, vc = (za - z_b) / DOOR_H, (zc - z_b) / DOOR_H
        P = [np.array([*F.pt(s0, CURT_T), za]), np.array([*F.pt(s1, CURT_T), za]),
             np.array([*F.pt(s1, CURT_T - out), zc]), np.array([*F.pt(s0, CURT_T - out), zc])]
        nrm = K.unit(np.cross(P[1] - P[0], P[3] - P[0]))
        if np.dot(nrm[:2], -F.n) < 0:
            nrm = -nrm
        uv = [K.cell_uv(r, c, 0.0, va, grid=2, inset=0.004), K.cell_uv(r, c, 1.0, va, grid=2, inset=0.004),
              K.cell_uv(r, c, 1.0, vc, grid=2, inset=0.004), K.cell_uv(r, c, 0.0, vc, grid=2, inset=0.004)]
        quad(mat, P, uv, nrm)
        if k < n - 1:                           # the step back to the next slat (faces up)
            Q = [np.array([*F.pt(s0, CURT_T - out), zc]), np.array([*F.pt(s1, CURT_T - out), zc]),
                 np.array([*F.pt(s1, CURT_T), zc]), np.array([*F.pt(s0, CURT_T), zc])]
            quad(mat, Q, [uv[3], uv[2], uv[2], uv[3]], np.array([0.0, 0.0, 1.0]))
    if back:
        uv = [K.cell_uv(r, c, 1.0, 0.0, grid=2), K.cell_uv(r, c, 0.0, 0.0, grid=2),
              K.cell_uv(r, c, 0.0, h / DOOR_H, grid=2), K.cell_uv(r, c, 1.0, h / DOOR_H, grid=2)]
        F.vquad("SSheet", s0, s1, CURT_T + 0.012, z_b, z_t, uv, out=False)


def door_node(uid):
    """The kit node of a locked unit's roll-up door (the game raises it): `DOOR-<unit id>` (no underscores, which
    split the kit's node names)."""
    return "DOOR-" + uid.replace("_", "-")


def door(F, sc, w, state, rng, plate=True, name="st_door", z0=None, h=DOOR_H, uid=None):
    """A roll-up door centred at s = sc, w wide and h tall from z0 (default the yard), at its plan state: curtain,
    guides, bottom rail, handle, lock. Collision of closed curtains is merged by the caller; a half-up curtain
    collides here. A locked unit's door (`uid` given) moves in the game (F with its key raises it, DESIGN_DELTAS 76):
    its curtain, rail, handle and lock are a node of their own, and its collision is its own volume under that node
    with the door's motion and its lock's key."""
    z0 = Y if z0 is None else z0
    s0, s1 = sc - w / 2, sc + w / 2
    top = z0 + h
    z_b = z0 + min(RAISE[state], h - 0.05)
    cell = int(rng.integers(0, 4))
    if state == "looted" and rng.random() < 0.5:
        z_b = top - 0.4                         # kicked in: the curtain hangs buckled below the lintel
    grp = door_node(uid) if state == "locked" and uid else None
    g.B.group = grp
    curtain(F, s0, s1, z_b, top, cell, rng, back=state in ("half", "up", "looted"))
    g.B.group = None
    for sa in (s0 - 0.035, s1 - 0.005):         # guides
        F.box("PGalv", sa, sa + 0.04, CURT_T - 0.03, CURT_T + 0.05, z0, top, collide=False)
    g.B.group = grp
    F.box("PGalv", s0 + 0.01, s1 - 0.01, CURT_T - 0.03, CURT_T + 0.025, z_b, z_b + 0.07, collide=False)
    F.box("PWinFrame", sc - 0.16, sc + 0.16, CURT_T - 0.045, CURT_T - 0.03, z_b + 0.08, z_b + 0.12, collide=False)
    p = F.pt(sc + 0.35, CURT_T - 0.05)
    if state in ("closed", "locked"):
        palette("chrome", (*p, z_b + 0.02), (0.05, 0.03, 0.09))                 # the hasp
        if state == "locked" or rng.random() < 0.12:
            q = F.pt(sc + 0.35, CURT_T - 0.09)
            palette("chrome", (*q, z_b + 0.0), (0.09, 0.07, 0.09))              # a disc lock
            q = F.pt(sc + 0.47, CURT_T - 0.07)
            palette("orange", (*q, z_b + 0.02), (0.11, 0.015, 0.16))             # the overlock tag
        else:
            q = F.pt(sc + 0.35, CURT_T - 0.08)
            palette("yellow", (*q, z_b - 0.03), (0.05, 0.025, 0.06))            # a padlock
    g.B.group = None
    if grp:                                     # the locked door's own collision: it rises with the curtain
        F.box("SCurtain", s0, s1, CURT_T - 0.02, CURT_T + 0.03, z0, top, name=f"st_door_{uid}", visual=False,
              phys="sheet_metal")
        vol = g.C.vols[-1]
        vol.update(parent=grp, door="lift", door_key=f"storage_{uid}", lock=f"key_storage_{uid.lower()}")
        LOCKED_DOORS[uid] = dict(node=grp, key=vol["lock"], s=sc, w=w, z0=z0, top=top)
    if state == "half":
        F.box("SCurtain", s0, s1, CURT_T - 0.02, CURT_T + 0.03, z_b, top, name=name + "_half", visual=False,
              phys="sheet_metal")
    if plate:
        q = F.pt(sc, PIER_T[0] - 0.004)
        K.sign(q, -F.n, 0.36, 0.13, top + 0.14, 0)


# ------------------------------------------------------------------ the rows
def bays():
    """The long-face bays: (k, centre s)."""
    return [(k, SIDE_Y0 + PITCH * (k + 0.5)) for k in range(RW["per_face"])]


def unit_lining(F, sa, sb, t_back, rng, walls=True, lamp=True, back=True, name="st_unit"):
    """The inside of an open unit (or a breezeway) between sa and sb, from the piers to t_back: concrete floor,
    corrugated side linings on their partitions (collide: sheet metal), the back lining, a ceiling light."""
    x0, y0, x1, y1 = F.rect(sa, sb, PIER_T[1], t_back)
    hquad("PYard", x0, y0, x1, y1, Y + 0.012)
    if walls:
        for s in (sa, sb):
            F.box("SSheet", s - 0.02, s + 0.02, PIER_T[1], t_back, Y, Y + LINTEL, name=name + "_side")
    rep = 2.0
    if back:
        F.vquad("SSheet", sa, sb, t_back - 0.006, Y, Y + LINTEL,
                [(sa / rep, Y / rep), (sb / rep, Y / rep), (sb / rep, (Y + LINTEL) / rep),
                 (sa / rep, (Y + LINTEL) / rep)], out=True)
    for tt in (1.2, 2.6):                        # purlins under the roof sheet
        F.box("PSteel", sa, sb, tt - 0.04, tt + 0.04, Y + LINTEL - 0.12, Y + LINTEL, collide=False)
    if lamp:
        c = F.pt((sa + sb) / 2, (PIER_T[1] + t_back) / 2)
        prop("flush_light", c[0], c[1], Y + LINTEL - 0.12, yaw=0.0)


def row(rid, x0, breeze, rng):
    x1 = x0 + ROW_W
    faces = dict(W=Face(x0, "y", 1), E=Face(x1, "y", -1), S=Face(ROW_Y0, "x", 1), N=Face(ROW_Y1, "x", -1))
    # long faces: piers, lintel, doors, collision runs, open units
    for fk in ("W", "E"):
        F = faces[fk]
        bl = bays()
        st = {k: UNITS.get(f"{rid}{fk}{k:02d}", dict(state="breeze"))["state"] for k, _ in bl}
        for k, s in bl:
            ROW_FOUND[f"{rid}{fk}{k:02d}"] = (st[k], F, s)
        # piers between the openings, one lintel over them
        edges = [ROW_Y0 + 0.2]
        for k, s in bl:
            edges += [s - DOOR_W / 2, s + DOOR_W / 2]
        edges.append(ROW_Y1 - 0.2)
        for a, b in zip(edges[0::2], edges[1::2]):
            F.box("SRender", a, b, *PIER_T, Y, Y + DOOR_H, name=f"st_{rid}{fk}_pier")
        F.box("SRender", ROW_Y0 + 0.2, ROW_Y1 - 0.2, *PIER_T, Y + DOOR_H, Y + LINTEL, name=f"st_{rid}{fk}_lintel")
        run = []
        for k, s in bl + [(None, None)]:
            state = st.get(k, "end")
            if state in ("closed", "locked"):
                uid = f"{rid}{fk}{k:02d}"
                if state == "locked" and run:    # a locked door moves: it leaves the run (door() gives it its own)
                    F.box("SCurtain", run[0] - DOOR_W / 2, run[-1] + DOOR_W / 2, CURT_T - 0.02, CURT_T + 0.03, Y,
                          Y + DOOR_H, name=f"st_{rid}{fk}_curtains", visual=False, phys="sheet_metal")
                    run = []
                door(F, s, DOOR_W, state, rng, name=f"st_{rid}{fk}{k:02d}", uid=uid if state == "locked" else None)
                if state == "closed":
                    interior_void(F, s - PITCH / 2, s + PITCH / 2)
                    run.append(s)
                else:
                    unit_lining(F, s - PITCH / 2, s + PITCH / 2, SPINE, rng, lamp=False, name=f"st_{rid}{fk}{k:02d}")
                continue
            if run:
                F.box("SCurtain", run[0] - DOOR_W / 2, run[-1] + DOOR_W / 2, CURT_T - 0.02, CURT_T + 0.03, Y,
                      Y + DOOR_H, name=f"st_{rid}{fk}_curtains", visual=False, phys="sheet_metal")
                run = []
            if k is None:
                break
            sa, sb = s - PITCH / 2, s + PITCH / 2
            if state == "breeze":
                if fk == "W":                    # the passage through the row, lined once
                    unit_lining(F, sa, sb, ROW_W - PIER_T[1], rng, back=False, name=f"st_{rid}_breeze")
                continue
            if state == "ajar":                  # raised 0.5 m: nobody fits; boxes in the dark behind it
                door(F, s, DOOR_W, state, rng, name=f"st_{rid}{fk}{k:02d}")
                F.box("SCurtain", s - DOOR_W / 2, s + DOOR_W / 2, CURT_T - 0.02, CURT_T + 0.03, Y + RAISE["ajar"],
                      Y + DOOR_H, name=f"st_{rid}{fk}{k:02d}_ajar", visual=False, phys="sheet_metal")
                interior_void(F, sa, sb)
                x0_, y0_, x1_, y1_ = F.rect(sa, sb, PIER_T[1], SPINE)
                hquad("SVoid", x0_, y0_, x1_, y1_, Y + 0.01)
                for kk in range(3):
                    c = F.pt(s + rng.uniform(-0.9, 0.9), rng.uniform(0.9, 2.6))
                    prop(["box_large", "box_medium", "box_stack"][kk], c[0], c[1], Y, yaw=rng.uniform(0, 360))
                continue
            door(F, s, DOOR_W, state, rng, name=f"st_{rid}{fk}{k:02d}")
            unit_lining(F, sa, sb, SPINE, rng, name=f"st_{rid}{fk}{k:02d}")
    # the spine (broken at the breezeway), cross walls behind the end units, the end units' side walls
    bz = [s for k, s in bays() if UNITS.get(f"{rid}W{k:02d}") is None]
    cuts = [ROW_Y0 + 4.4] + [v for s in bz for v in (s - PITCH / 2, s + PITCH / 2)] + [ROW_Y1 - 4.4]
    for a, b in zip(cuts[0::2], cuts[1::2]):
        box("SVoid", x0 + SPINE, a, Y, x0 + SPINE + 0.2, b, Y + LINTEL, name=f"st_{rid}_spine", phys="concrete")
    for yc in (ROW_Y0 + 4.4, ROW_Y1 - 4.6):
        box("SVoid", x0 + PIER_T[1], yc, Y, x1 - PIER_T[1], yc + 0.2, Y + LINTEL, name=f"st_{rid}_cross",
            phys="concrete")
    # end faces: 4.6 m doors between piers, one lintel
    for fk in ("S", "N"):
        F = faces[fk]
        u = UNITS[f"{rid}{fk}00"]
        sc = x0 + ROW_W / 2
        ROW_FOUND[f"{rid}{fk}00"] = (u["state"], F, sc)
        F.box("SRender", x0 + PIER_T[0], sc - 2.3, *PIER_T, Y, Y + DOOR_H, name=f"st_{rid}{fk}_pier")
        F.box("SRender", sc + 2.3, x1 - PIER_T[0], *PIER_T, Y, Y + DOOR_H, name=f"st_{rid}{fk}_pier")
        F.box("SRender", x0 + PIER_T[0], x1 - PIER_T[0], *PIER_T, Y + DOOR_H, Y + LINTEL, name=f"st_{rid}{fk}_lintel")
        door(F, sc, 4.6, u["state"], rng, name=f"st_{rid}{fk}", uid=f"{rid}{fk}00" if u["state"] == "locked" else None)
        if u["state"] == "closed":
            F.box("SCurtain", sc - 2.3, sc + 2.3, CURT_T - 0.02, CURT_T + 0.03, Y, Y + DOOR_H,
                  name=f"st_{rid}{fk}_curtain", visual=False, phys="sheet_metal")
        if u["state"] in ("half", "up", "looted"):
            ya, yb = (ROW_Y0 + PIER_T[1], ROW_Y0 + 4.4) if fk == "S" else (ROW_Y1 - 4.4, ROW_Y1 - PIER_T[1])
            hquad("PYard", x0 + PIER_T[1], ya, x1 - PIER_T[1], yb, Y + 0.012)
            for xx, nn in ((x0 + PIER_T[1], 1), (x1 - PIER_T[1], -1)):
                Face(xx, "y", nn).vquad("SSheet", ya, yb, 0.006, Y, Y + LINTEL,
                                        [(ya / 2, Y / 2), (yb / 2, Y / 2), (yb / 2, (Y + LINTEL) / 2),
                                         (ya / 2, (Y + LINTEL) / 2)], out=False)
            yc = yb - 0.006 if fk == "S" else ya + 0.006   # the back: the cross wall's face
            Face(yc, "x", -1 if fk == "S" else 1).vquad(
                "SSheet", x0 + PIER_T[1], x1 - PIER_T[1], 0.0, Y, Y + LINTEL,
                [(x0 / 2, Y / 2), (x1 / 2, Y / 2), (x1 / 2, (Y + LINTEL) / 2), (x0 / 2, (Y + LINTEL) / 2)], out=False)
            c = ((x0 + x1) / 2, (ya + yb) / 2)
            prop("flush_light", c[0], c[1], Y + LINTEL - 0.12, yaw=0.0)
    # the roof: a walkable corrugated deck (ridges across the row), its underside, eaves, fascia, gutters
    rx0, rx1, ry0, ry1 = x0 - 0.15, x1 + 0.15, ROW_Y0 - 0.15, ROW_Y1 + 0.15
    box("PRoofSheet", x0, ROW_Y0, Y + LINTEL, x1, ROW_Y1, Y + ROOF, name=f"st_{rid}_roof", visual=False)
    hquad("PRoofSheet", rx0, ry0, rx1, ry1, Y + ROOF, up=True, uv_swap=True)
    hquad("PSteel", rx0, ry0, rx1, ry1, Y + LINTEL, up=False)
    for fk, F in faces.items():
        lo, hi = ((ry0, ry1) if fk in ("W", "E") else (rx0 - 0.04, rx1 + 0.04))
        F.box("STeal", lo, hi, -0.19, -0.15, Y + LINTEL - 0.04, Y + ROOF + 0.12, collide=False)
        if fk in ("W", "E"):
            q0, q1 = F.pt(ROW_Y0 - 0.1, -0.27), F.pt(ROW_Y1 + 0.1, -0.27)
            K.tube("PGalv", [(q0[0], q0[1], Y + LINTEL + 0.02), (q1[0], q1[1], Y + LINTEL + 0.02)], 0.065, 8)
            for k, s in bays()[2::5]:
                q = F.pt(s + PITCH / 2, PIER_T[0])
                K.downpipe(q[0], q[1], Y + LINTEL + 0.02, Y, -F.n)
    # roof plant: box vents along the spine, rooflights either side, moss and puddles
    for k, y in enumerate(np.arange(ROW_Y0 + 8.0, ROW_Y1 - 4.0, 12.0)):
        cx = x0 + SPINE + 0.1
        box("PGalv", cx - 0.36, y - 0.36, Y + ROOF, cx + 0.36, y + 0.36, Y + ROOF + 0.42, name=f"st_{rid}_vent",
            phys="sheet_metal")
        box("PGalv", cx - 0.46, y - 0.46, Y + ROOF + 0.42, cx + 0.46, y + 0.46, Y + ROOF + 0.5, collide=False)
        for nn in ((1, 0), (-1, 0)):
            K.louvre((cx + nn[0] * 0.36, y), nn, 0.6, 0.32, Y + ROOF + 0.05)
    for k, y in enumerate(np.arange(ROW_Y0 + 5.0, ROW_Y1 - 3.0, 6.0)):
        xx = x0 + (2.0 if k % 2 else 6.0)
        if abs(y - (ROW_Y0 + 8.0)) % 12.0 < 1.6:
            continue
        hquad("Glass", xx - 0.6, y - 1.2, xx + 0.6, y + 1.2, Y + ROOF + 0.006)
    for k in range(6):
        px, py = x0 + rng.uniform(1.5, 6.5), rng.uniform(ROW_Y0 + 4, ROW_Y1 - 4)
        K.ground_decal("puddle" if k % 2 else "litter", (px, py), Y + ROOF + 0.01, rng.uniform(1.4, 2.6),
                       rng.uniform(1.2, 2.4), rng.uniform(0, 3.1), mat="PPuddle" if k % 2 else "PDecal")
    # ladders at both ends on alternating faces
    for k, (fk, yy) in enumerate((("W", ROW_Y0 + 2.2), ("E", ROW_Y1 - 2.2)) if rid in ("R1", "R3", "R5")
                                 else (("E", ROW_Y0 + 2.2), ("W", ROW_Y1 - 2.2))):
        ladder(faces[fk], yy, Y, Y + ROOF, name=f"st_{rid}_ladder")
    # weathering: grime at the pier feet, rust runs and streaks from the gutter
    for fk in ("W", "E"):
        F = faces[fk]
        for k, s in bays():
            if rng.random() < 0.7:
                q = F.pt(s + PITCH / 2, PIER_T[0])
                K.wall_decal("grime0" if rng.random() < 0.6 else "grime1", (q[0], q[1], Y + 0.6), -F.n, 0.62, 0.6,
                             lift=0.006)
            if rng.random() < 0.35:
                q = F.pt(s + PITCH / 2, PIER_T[0])
                K.wall_decal("rust1" if rng.random() < 0.5 else "soot1", (q[0], q[1], Y + LINTEL - 0.05), -F.n,
                             0.6, rng.uniform(0.8, 1.8), lift=0.006)


def interior_void(F, sa, sb):
    """Behind a closed curtain: a dark lining (seen only through a bullet hole), visual."""
    F.vquad("SVoid", sa, sb, SPINE - 0.01, Y, Y + LINTEL, [(0, 0)] * 4, out=True)


def ladder(F, s, z0, z_roof, name="st_ladder"):
    """A caged wall ladder (the catalog wall_ladder's design, built here so its collision stops at the roof edge
    and a player mantles over it): galvanised stiles, rungs, wall brackets, grab hoops over the fascia, a cage
    from 2.1 m. Collision: a player clip over its footprint up to just under the roof (bullets pass)."""
    t = PIER_T[0] - 0.2
    top = z_roof + 1.0
    for ds in (-0.22, 0.22):
        a, b = F.pt(s + ds, t), F.pt(s + ds, PIER_T[0] - 0.02)
        K.tube("PGalv", [(a[0], a[1], z0), (a[0], a[1], top - 0.25)], 0.025, 6)
        K.tube("PGalv", K.fillet([(a[0], a[1], top - 0.25), (a[0], a[1], top), (*F.pt(s + ds, 0.25), top),
                                  (*F.pt(s + ds, 0.4), z_roof + 0.02)], 0.15), 0.025, 6)
        for z in (z0 + 0.4, z0 + 1.6, z0 + 2.6):
            K.tube("PGalv", [(a[0], a[1], z), (b[0], b[1], z)], 0.018, 4)
    for z in np.arange(z0 + 0.28, z_roof + 0.6, 0.28):
        a, b = F.pt(s - 0.22, t), F.pt(s + 0.22, t)
        K.tube("PGalv", [(a[0], a[1], z), (b[0], b[1], z)], 0.016, 4)
    for z in np.arange(z0 + 2.1, top - 0.3, 0.75):                     # the cage hoops
        pts = []
        for ang in np.linspace(0, math.pi, 9):
            pts.append((*F.pt(s + 0.36 * math.cos(ang), t - 0.36 * math.sin(ang) * 1.6 + 0.0), z))
        K.tube("PGalv", pts, 0.014, 4)
    for ang in (0.35, 1.2, 1.95, 2.8):
        q = F.pt(s + 0.36 * math.cos(ang), t - 0.36 * math.sin(ang) * 1.6)
        K.tube("PGalv", [(q[0], q[1], z0 + 2.1), (q[0], q[1], top - 0.3)], 0.012, 4)
    F.box("PGalv", s - 0.38, s + 0.38, t - 0.62, PIER_T[0], z0, z_roof - 0.12, name=name, kind="player_clip",
          visual=False, phys="metal_heavy")


# ------------------------------------------------------------------ walls with openings, stairs, rails, windows
def wall(F, s0, s1, t0, t1, z0, z1, ops, mat, name, **kw):
    """A wall in face F (s0..s1 along, t0..t1 thick, z0..z1) with rectangular openings (sa, sb, za, zb) cut out:
    the solid part as a grid of boxes between the openings' edges (none overlapping another)."""
    ops = [o for o in ops if o[1] > s0 and o[0] < s1 and o[3] > z0 and o[2] < z1]
    cuts = sorted({s0, s1, *[min(s1, max(s0, o[0])) for o in ops], *[min(s1, max(s0, o[1])) for o in ops]})
    for sa, sb in zip(cuts[:-1], cuts[1:]):
        if sb - sa < 0.01:
            continue
        holes = sorted((o[2], o[3]) for o in ops if o[0] <= sa + 1e-6 and o[1] >= sb - 1e-6)
        z = z0
        spans = []
        for zb, zt in holes:
            if zb > z:
                spans.append((z, zb))
            z = max(z, zt)
        if z < z1:
            spans.append((z, z1))
        for za, zc in spans:
            if zc - za > 0.01:
                F.box(mat, sa, sb, t0, t1, za, zc, name=name, **kw)


def window(F, sa, sb, za, zb, rng, t_wall=0.3, glass_p=0.7, bars=False, name="st_win"):
    """A framed window in the opening (sa..sb, za..zb) of a wall t_wall thick on face F: frame, sill, glass (some
    panes broken out), optional security bars."""
    a = F.pt(0.0, t_wall / 2)
    K.frame_opening(a, F.d, -F.n, t_wall, sa, sb, za, zb, False, rng, sill_mat="PConcrete")
    if rng.random() < glass_p:
        F.box("Glass", sa, sb, t_wall / 2 - 0.01, t_wall / 2 + 0.01, za, zb, name=name, phys="glass")
    if bars:
        for s in np.arange(sa + 0.12, sb - 0.05, 0.14):
            q = F.pt(s, -0.03)
            K.tube("PWinFrame", [(q[0], q[1], za - 0.05), (q[0], q[1], zb + 0.05)], 0.012, 4)


def doorway(F, sa, sb, za, zb, rng, t_wall=0.3, leaf="STeal", swing=None):
    """A framed personnel doorway with its leaf swung open (visual)."""
    a = F.pt(0.0, t_wall / 2)
    K.frame_opening(a, F.d, -F.n, t_wall, sa, sb, za, zb, True, rng)
    if leaf:
        K.door_leaf(a, F.d, -F.n, t_wall, sa, sb, za, zb, rng, mat=leaf, swing=swing)


def stair(name, x0, y0, x1, y1, z0, z1, axis, mat="PSteel", steps=True, visual_mat=None):
    """A straight stair from z0 to z1 rising along `axis` ('+x', '-x', '+y', '-y') over the rect: a walkable wedge
    (collision) and visible treads and stringers (the plant's ramp)."""
    sgn = 1 if axis[0] == "+" else -1
    along_x = axis[1] == "x"
    lo, hi = (x0, x1) if along_x else (y0, y1)
    start, end = (lo, hi) if sgn > 0 else (hi, lo)
    pts = []
    for t, z in ((start, z0), (end, z1)):
        for u in ((y0, y1) if along_x else (x0, x1)):
            q = (t, u) if along_x else (u, t)
            pts.append((q[0], q[1], z0 - 0.15))
            pts.append((q[0], q[1], z))
    g.emit_hull(visual_mat or mat, pts, name=name, visual=not steps)
    if steps:
        n = max(2, int(round((z1 - z0) / 0.18)))
        run = (hi - lo) / n
        for i in range(n):
            z = z0 + (z1 - z0) * (i + 1) / n
            t0 = start + sgn * run * i
            t1 = t0 + sgn * run
            a_, b_ = min(t0, t1), max(t0, t1)
            if along_x:
                box(mat, a_, y0, z - 0.05, b_, y1, z, collide=False)
            else:
                box(mat, x0, a_, z - 0.05, x1, b_, z, collide=False)
        for u in ((y0, y1) if along_x else (x0, x1)):
            q0 = (start, u) if along_x else (u, start)
            q1 = (end, u) if along_x else (u, end)
            g.beam(mat, (q0[0], q0[1], z0 - 0.22), (q1[0], q1[1], z1 - 0.22), 0.06, 0.22, collide=False)


def rail(a, b, z, h=1.1, mat="PGalv", name="st_rail", posts=1.5):
    """A railing along a-b at deck height z: round posts, a top and a knee rail (bullets pass) and a player clip
    to the rail's top."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    if L < 0.1:
        return
    d = (b - a) / L
    n = max(1, int(round(L / posts)))
    for i in range(n + 1):
        p = a + d * (L * i / n)
        K.tube(mat, [(p[0], p[1], z), (p[0], p[1], z + h)], 0.024, 6)
    for zz in (h - 0.025, h * 0.5):
        K.tube(mat, [(a[0], a[1], z + zz), (b[0], b[1], z + zz)], 0.022, 6)
    seg(mat, a, b, z, z + h, 0.08, name=name, kind="player_clip", visual=False)


def banded_wall(F, s0, s1, z_foot, z_band, z_top, ops, name, t=0.3, band="SRenderTeal", body="SRender"):
    """An outer wall of the block or the office: the teal-green band up to z_band, beige render above."""
    wall(F, s0, s1, 0.0, t, z_foot, z_band, ops, band, name)
    wall(F, s0, s1, 0.0, t, z_band, z_top, ops, body, name)


def lamp_tubes(x0, y0, x1, y1, z, z_floor, rng, every=4.0, along="y", fallen=0.15):
    """LED panels under a ceiling at z along a corridor (catalog led_panel; some lie fallen on the floor)."""
    if along == "y":
        pts = [((x0 + x1) / 2, y) for y in np.arange(y0 + every / 2, y1, every)]
    else:
        pts = [(x, (y0 + y1) / 2) for x in np.arange(x0 + every / 2, x1, every)]
    for x, y in pts:
        yaw = 90.0 if along == "y" else 0.0
        if rng.random() < fallen:
            prop("led_panel", x + rng.normal(0, 0.25), y + rng.normal(0, 0.3), z_floor + 0.05,
                 yaw=yaw + rng.normal(0, 25), tilt=(180.0, 0.0))
        else:
            prop("led_panel", x, y, z, yaw=yaw)


# ------------------------------------------------------------------ the two-storey block
BX0, BY0, BX1, BY1 = PLAN["structures"][0]["at"]       # 1189, 806, 1207, 862
WT = 0.3
HALL_N = 816.0                                          # the goods-in hall's north wall (816.0 .. 816.3)
COR = (1196.8, 1199.2)                                  # the central corridor (x)
CROSS = (836.8, 840.6)                                  # the cross corridor (y), both floors
LOBBY = (816.3, 818.3)                                  # the upper floor's lobby strip from the hall's gallery
NCROSS = (859.8, BY1 - WT)                              # the upper floor's north cross corridor


def groups_bays(groups, pitch, margin=0.2):
    """Bay centres filling each (y0, y1) group at `pitch`, centred in the group."""
    out = []
    for a, b in groups:
        n = int((b - a - margin) // pitch)
        start = a + (b - a - n * pitch) / 2
        out += [start + pitch * (k + 0.5) for k in range(n)]
    return out


def block_unit_state(floor, col, s, pitch):
    """The plan's block units (BLOCK_UNITS) by floor and position (the bay whose centre is nearest); everything
    else is closed."""
    for bu in PLAN["block_units"]:
        if bu["floor"] != floor:
            continue
        x, y = bu["at"]
        if col(x) and -pitch / 2 <= y - s < pitch / 2:
            return bu["state"], bu["id"]
    return "closed", None


def unit_row(F, centres, w, h, z0, pitch, depth, rng, floor, col, name, plate=True):
    """A row of roll-up doors along face F (absolute s): the closed and locked curtains' collision merged per run
    of neighbours, the open and locked units lined (side partitions collide) and the open ones lit. Returns the
    plan's units found here: {id: (state, centre point)}."""
    found = {}
    runs, cur = [], []
    for k, s in enumerate(centres):
        st, uid = block_unit_state(floor, col, s, pitch)
        door(F, s, w, st, rng, plate=plate, name=f"{name}_{k}", z0=z0, h=h, uid=uid if st == "locked" else None)
        if st == "closed":                      # a locked door moves: door() gives it its own collision
            if cur and abs(s - cur[-1] - pitch) > 0.01:
                runs.append(cur)
                cur = []
            cur.append(s)
        else:
            if cur:
                runs.append(cur)
            cur = []
        if st == "closed":
            continue
        sa, sb = s - pitch / 2, s + pitch / 2
        x0, y0, x1, y1 = F.rect(sa, sb, 0.12, depth)
        hquad("PYard", x0, y0, x1, y1, z0 + 0.012)
        for ss in (sa, sb):
            F.box("SSheet", ss - 0.02, ss + 0.02, 0.12, depth, z0, z0 + 3.2, name=name + "_side")
        F.vquad("SSheet", sa, sb, depth - 0.006, z0, z0 + 3.2, [(sa / 2, 0), (sb / 2, 0), (sb / 2, 1.6), (sa / 2, 1.6)])
        c = F.pt(s, depth / 2)
        if st != "locked":
            prop("flush_light", c[0], c[1], z0 + 3.18, yaw=0.0)
        found[uid] = (st, z0, F, s, pitch, depth)
    if cur:
        runs.append(cur)
    for r in runs:
        F.box("SCurtain", r[0] - w / 2, r[-1] + w / 2, CURT_T - 0.02, CURT_T + 0.03, z0, z0 + h,
              name=name + "_curtains", visual=False, phys="sheet_metal")
    BLOCK_FOUND.update(found)
    return found


BLOCK_FOUND = {}                                         # the block's plan units, as built: {id: (state, ...)}


def strip(F, a, b, t0, t1, za, zb, ops, mat):
    """A band on a face between a and b, broken where an opening crosses its height (visual)."""
    cuts = [(a, b)]
    for o in sorted(ops):
        if o[3] <= za or o[2] >= zb:
            continue
        out = []
        for c0, c1 in cuts:
            if o[1] <= c0 or o[0] >= c1:
                out.append((c0, c1))
                continue
            if o[0] > c0:
                out.append((c0, o[0]))
            if o[1] < c1:
                out.append((o[1], c1))
        cuts = out
    for c0, c1 in cuts:
        F.box(mat, c0, c1, t0, t1, za, zb, collide=False)


def corridor_wall(F, segs, z0, z_ceil, centres, rng, floor, col, name, w=1.5, h=2.2, pitch=2.4, depth=3.7):
    """A corridor side in segments (s0, s1): a 2.4 m sheet partition with the indoor units' doors, weld mesh up to
    the ceiling (bullets and sight pass, a player clip stops players), the doors."""
    ops = [(s - w / 2, s + w / 2, z0, z0 + h) for s in centres]
    for s0, s1 in segs:
        wall(F, s0, s1, 0.0, 0.1, z0, z0 + 2.4, ops, "SSheet", name + "_wall", phys="sheet_metal")
        hz = z_ceil - z0 - 2.4
        for out in (True, False):
            F.vquad("SMesh", s0, s1, 0.05 + (-0.002 if out else 0.002), z0 + 2.4, z_ceil,
                    [(s0 / 0.5, 0), (s1 / 0.5, 0), (s1 / 0.5, hz / 0.5), (s0 / 0.5, hz / 0.5)], out=out)
        F.box("PGalv", s0, s1, -0.01, 0.11, z0 + 2.4, z0 + 2.46, collide=False)
        F.box("SMesh", s0, s1, 0.02, 0.08, z0 + 2.4, z_ceil, name=name + "_mesh", kind="player_clip", visual=False,
              phys="metal_heavy")
    return unit_row(F, centres, w, h, z0, pitch, depth, rng, floor, col, name, plate=True)


def block(rng):
    GF, HALL, UF, RF = Y + 0.1, Y + 1.2, Y + 3.6, Y + 7.2
    PAR = RF + 1.0
    x0, y0, x1, y1 = BX0, BY0, BX1, BY1
    ix0, iy0, ix1, iy1 = x0 + WT, y0 + WT, x1 - WT, y1 - WT
    FS, FE, FN, FW = Face(y0, "x", 1), Face(x1, "y", -1), Face(y1, "x", -1), Face(x0, "y", 1)
    # slabs: the ground floor, the raised goods-in hall, the upper floor, the roof (cut round the roof stair)
    box("PConcrete", x0, y0, Y - 0.3, x1, y1, GF, name="st_blk_floor")
    box("PConcrete", ix0, iy0, GF, ix1, HALL_N, HALL, name="st_blk_hall")
    box("PConcrete", ix0, HALL_N + 0.3, UF - 0.3, ix1, iy1, UF, name="st_blk_upper")
    so = (1196.8, 851.0, 1198.2, 856.8)                 # the roof stair's opening
    for r in ((ix0, iy0, ix1, so[1]), (ix0, so[3], ix1, iy1), (ix0, so[1], so[0], so[3]), (so[2], so[1], ix1, so[3])):
        box("PConcrete", *r[:2], RF - 0.3, *r[2:], RF, name="st_blk_roof")
    hquad("PRoof", ix0, iy0, ix1, iy1, RF + 0.004)
    # outer walls (the band, beige above, a parapet) with their openings
    dock_doors = [(1191.5, 1194.5), (1200.5, 1203.5)]
    drive = groups_bays([(HALL_N + 0.3, CROSS[0]), (CROSS[1], iy1)], 3.2)
    ext_up = groups_bays([(LOBBY[1], CROSS[0]), (CROSS[1], NCROSS[0])], 3.2)
    south_ops = [(a, b, HALL, HALL + 3.0) for a, b in dock_doors]
    south_ops += [(xx - 0.9, xx + 0.9, RF - 2.2, RF - 1.1) for xx in (1192.0, 1198.0, 1204.0)]
    west_ops = [(s - DOOR_W / 2, s + DOOR_W / 2, GF, GF + DOOR_H) for s in drive]
    west_ops += [(s - DOOR_W / 2, s + DOOR_W / 2, UF, UF + DOOR_H) for s in ext_up]
    west_ops += [(838.2, 839.2, GF, GF + 2.1), (838.2, 839.2, UF, UF + 2.1), (860.3, 861.3, UF, UF + 2.1)]
    west_ops += [(809.0, 812.0, HALL + 2.8, HALL + 3.8)]
    east_ops = [(s - DOOR_W / 2, s + DOOR_W / 2, GF, GF + DOOR_H) for s in drive]
    east_ops += [(838.2, 839.2, GF, GF + 2.1)]
    east_ops += [(s - 0.6, s + 0.6, UF + 2.0, UF + 2.7) for s in (824.0, 834.0, 846.0, 856.0)]
    north_ops = [(1197.4, 1198.6, GF, GF + 2.2), (1197.2, 1198.8, UF + 1.1, UF + 2.2), (1191.0, 1192.4, UF + 1.1, UF + 2.0)]
    for F, a, b, ops, nm in ((FS, x0, x1, south_ops, "s"), (FE, y0, y1, east_ops, "e"), (FN, x0, x1, north_ops, "n"),
                             (FW, y0, y1, west_ops, "w")):
        lo = a + (WT if F in (FE, FW) else 0.0)
        hi = b - (WT if F in (FE, FW) else 0.0)
        banded_wall(F, lo, hi, Y - 0.3, Y + 1.25, PAR, ops, f"st_blk_{nm}")
        F.box("STeal", a - 0.03, b + 0.03, -0.04, WT + 0.04, PAR, PAR + 0.07, collide=False)
        strip(F, a, b, -0.05, -0.0, Y + 1.25, Y + 1.32, ops, "STeal")
        K.wall_streaks(F.pt(a, -0.0), F.pt(b, -0.0), -F.n, PAR, rng, h=(0.9, 1.8))
        for k in range(int((b - a) / 2.6)):
            s = a + (k + 0.5) * (b - a) / int((b - a) / 2.6)
            if not any(o[0] - 0.2 < s < o[1] + 0.2 and o[2] < Y + 1.0 for o in ops):
                q = F.pt(s, 0.0)
                K.wall_decal("grime0", (q[0], q[1], Y + 0.9), -F.n, (b - a) / int((b - a) / 2.6), 0.9, lift=0.012)
    for xx, yy, nn in ((x0, y0 + 0.6, (-1, 0)), (x1, y0 + 0.6, (1, 0)), (x1, y1 - 0.6, (1, 0)), (x0, y1 - 0.6, (-1, 0))):
        K.downpipe(xx, yy, PAR, Y, nn)
    # the dock doors: one stuck 2.4 m up (the way in), one shut
    door(FS, 1193.0, 3.0, "up", rng, z0=HALL, h=3.0, plate=False)
    door(FS, 1202.0, 3.0, "closed", rng, z0=HALL, h=3.0, plate=False)
    FS.box("SCurtain", 1200.5, 1203.5, CURT_T - 0.02, CURT_T + 0.03, HALL, HALL + 3.0, name="st_blk_dock_shut",
           visual=False, phys="sheet_metal")
    for xx in (1192.0, 1198.0, 1204.0):
        window(FS, xx - 0.9, xx + 0.9, RF - 2.2, RF - 1.1, rng)
    # the outer units: drive-up doors on both long faces, the upper units onto the walkway
    west = lambda x: x < 1193.0                              # noqa: E731
    east = lambda x: x > 1203.0                              # noqa: E731
    unit_row(FW, drive, DOOR_W, DOOR_H, GF, 3.2, 3.5, rng, "ground", west, "st_blk_wd")
    unit_row(FE, drive, DOOR_W, DOOR_H, GF, 3.2, 3.5, rng, "ground", east, "st_blk_ed")
    unit_row(FW, ext_up, DOOR_W, DOOR_H, UF, 3.2, 3.8, rng, "upper", west, "st_blk_wu")
    # personnel doors and windows
    doorway(FW, 838.2, 839.2, GF, GF + 2.1, rng)
    doorway(FW, 838.2, 839.2, UF, UF + 2.1, rng)
    doorway(FW, 860.3, 861.3, UF, UF + 2.1, rng)
    doorway(FE, 838.2, 839.2, GF, GF + 2.1, rng)
    doorway(FN, 1197.4, 1198.6, GF, GF + 2.2, rng)
    window(FN, 1197.2, 1198.8, UF + 1.1, UF + 2.2, rng)
    window(FN, 1191.0, 1192.4, UF + 1.1, UF + 2.0, rng)
    window(FW, 809.0, 812.0, HALL + 2.8, HALL + 3.8, rng)
    for s in (824.0, 834.0, 846.0, 856.0):
        K.louvre(FE.pt(s, -0.02), -FE.n, 1.2, 0.7, UF + 2.0)
        FE.box("SVoid", s - 0.6, s + 0.6, 0.1, 0.25, UF + 2.0, UF + 2.7, collide=False)
    # interior partitions (sheet metal, continuous: a bullet crosses at most two of them)
    for (xa, xb) in ((1192.9, 1193.0), (1203.0, 1203.1)):
        for ya, yb in ((HALL_N + 0.3, CROSS[0]), (CROSS[1], iy1)):
            box("SSheet", xa, ya, GF, xb, yb, UF - 0.3, name="st_blk_part0", phys="sheet_metal")
    for ya, yb in ((LOBBY[1], CROSS[0]), (CROSS[1], NCROSS[0])):
        box("SSheet", 1193.2, ya, UF, 1193.3, yb, RF - 0.3, name="st_blk_part1", phys="sheet_metal")
    for yy in (CROSS[0] - 0.1, CROSS[1]):                     # the cross corridors' sides
        for xa, xb in ((ix0, COR[0]), (COR[1], ix1)):
            box("SSheet", xa, yy, GF, xb, yy + 0.1, UF - 0.3, name="st_blk_xpart0", phys="sheet_metal")
        box("SSheet", ix0, yy, UF, COR[0], yy + 0.1, RF - 0.3, name="st_blk_xpart1", phys="sheet_metal")
    box("SSheet", COR[1], CROSS[0] - 0.1, UF, ix1, CROSS[1] + 0.1, RF - 0.3, name="st_blk_xpart1e",
        phys="sheet_metal", visual=False)
    box("SSheet", ix0, LOBBY[1], UF, COR[0], LOBBY[1] + 0.1, RF - 0.3, name="st_blk_lobby", phys="sheet_metal")
    box("SSheet", ix0, NCROSS[0] - 0.1, UF, COR[0], NCROSS[0], RF - 0.3, name="st_blk_ncross", phys="sheet_metal")
    # the corridors with the indoor units' doors
    in_g = groups_bays([(819.8, CROSS[0]), (CROSS[1], iy1)], 2.4)
    in_u = groups_bays([(LOBBY[1], CROSS[0]), (CROSS[1], NCROSS[0])], 2.4)
    deep_u = groups_bays([(HALL_N + 0.3, CROSS[0]), (CROSS[1], iy1)], 3.2)
    cw = lambda x: 1193.0 < x < 1196.8                          # noqa: E731
    ce = lambda x: 1199.2 < x < 1203.0                          # noqa: E731
    cd = lambda x: x > 1199.2                                   # noqa: E731
    gw = [(HALL_N + 0.3, CROSS[0]), (CROSS[1], iy1)]
    corridor_wall(Face(COR[0], "y", -1), gw, GF, UF - 0.3, in_g, rng, "ground", cw, "st_blk_cgw")
    corridor_wall(Face(COR[1], "y", 1), gw, GF, UF - 0.3, in_g, rng, "ground", ce, "st_blk_cge")
    corridor_wall(Face(COR[0], "y", -1), [(LOBBY[1], CROSS[0]), (CROSS[1], NCROSS[0])], UF, RF - 0.3, in_u, rng,
                  "upper", cw, "st_blk_cuw", depth=3.45)
    corridor_wall(Face(COR[1], "y", 1), [(HALL_N + 0.3, iy1)], UF, RF - 0.3, deep_u, rng, "upper", cd, "st_blk_cue",
                  w=2.0, pitch=3.2, depth=7.3)
    # the corridors' floors, lights
    hquad("PTile", COR[0], HALL_N + 0.3, COR[1], iy1, GF + 0.006)
    hquad("PTile", COR[0], LOBBY[0], COR[1], iy1, UF + 0.006)
    lamp_tubes(COR[0], 820.0, COR[1], iy1, UF - 0.3, GF, rng)
    lamp_tubes(COR[0], LOBBY[0], COR[1], iy1, RF - 0.3, UF, rng)
    lamp_tubes(ix0, CROSS[0], ix1, CROSS[1], UF - 0.3, GF, rng, along="x", every=5.0)
    # the steps from the hall down into the ground corridor, the hall's north wall
    stair("st_blk_steps", COR[0] + 0.05, HALL_N + 0.3, COR[1] - 0.05, 819.8, GF, HALL, "-y", mat="PConcrete")
    wall(Face(HALL_N, "x", 1), ix0, ix1, 0.0, 0.3, GF, RF - 0.3,
         [(COR[0], COR[1], GF, HALL + 2.3), (1191.2, 1192.4, UF, UF + 2.1)], "SRender", "st_blk_hallwall")
    doorway(Face(HALL_N, "x", 1), 1191.2, 1192.4, UF, UF + 2.1, rng)
    # the hall: the stair up to the gallery landing, the dead goods lift, racking
    stair("st_blk_hallstair", ix0 + 0.05, 807.6, ix0 + 1.6, 814.2, HALL, UF, "+y")
    box("PSteel", ix0, 814.2, UF - 0.2, 1192.8, HALL_N, UF, name="st_blk_landing")
    hquad("PGrating", ix0, 814.2, 1192.8, HALL_N, UF + 0.004)
    for k in range(9):                                   # the stair's handrail (visual)
        y = 807.6 + 6.6 * k / 8
        z = HALL + (UF - HALL) * k / 8
        K.tube("PGalv", [(ix0 + 1.62, y, z), (ix0 + 1.62, y, z + 1.0)], 0.022, 6)
    K.tube("PGalv", [(ix0 + 1.62, 807.6, HALL + 1.0), (ix0 + 1.62, 814.2, UF + 1.0)], 0.022, 6)
    rail((ix0 + 1.6, 814.2), (1192.8, 814.2), UF, name="st_blk_landrail")
    rail((1192.8, 814.2), (1192.8, HALL_N - 0.05), UF, name="st_blk_landrail")
    for xx in (ix0 + 1.6, 1192.8):
        box("PSteel", xx - 0.06, 814.15, HALL, xx + 0.06, 814.27, UF - 0.2, name="st_blk_landpost", phys="metal_heavy")
    box("SRender", 1203.6, 812.4, HALL, ix1, HALL_N, RF - 0.3, name="st_blk_lift")
    FL = Face(1203.6, "y", 1)
    FL.box("STeal", 813.3, 815.2, -0.04, 0.0, HALL, HALL + 2.2, collide=False)
    FL.box("PWinFrame", 814.24, 814.26, -0.05, -0.04, HALL, HALL + 2.2, collide=False)
    racking(1205.5, 807.0, 811.8, HALL, rng)
    # the roof: the stair up through its opening, railings round it, the propped hatch lid, plant and puddles
    stair("st_blk_roofstair", 1196.9, so[1], 1198.1, so[3], UF, RF, "+y")
    rail((so[0] - 0.05, so[1] - 0.05), (so[2] + 0.05, so[1] - 0.05), RF, name="st_blk_roofrail")
    rail((so[0] - 0.05, so[1] - 0.05), (so[0] - 0.05, so[3]), RF, name="st_blk_roofrail")
    rail((so[2] + 0.05, so[1] - 0.05), (so[2] + 0.05, so[3]), RF, name="st_blk_roofrail")
    g.emit_box("STeal", (so[0] - 0.12, (so[1] + so[3]) / 2, RF), (0.06, 1.4, 1.0), 0.0, collide=False)
    for hx, hy in ((1201.5, 828.0), (1201.5, 846.0)):
        box("PPanelBlue", hx - 1.5, hy - 1.0, RF, hx + 1.5, hy + 1.0, RF + 1.5, name="st_blk_hvac", phys="metal_heavy")
        for fx in (hx - 0.75, hx + 0.75):
            K.band("PGalv", fx, hy, RF + 1.5, RF + 1.72, 0.58, 20)
            K.disc("PWinFrame", fx, hy, RF + 1.52, 0.56, 20)
        K.louvre((hx + 1.5, hy), (1, 0), 1.6, 0.9, RF + 0.3)
        K.tube("PGalv", K.fillet([(hx - 1.5, hy, RF + 0.9), (1193.0, hy, RF + 0.9), (1193.0, hy, RF + 0.05)], 0.6),
               0.24, 10)
    for k in range(7):
        K.ground_decal("puddle" if k % 2 else "grime1", (rng.uniform(ix0 + 1, ix1 - 1), rng.uniform(iy0 + 2, iy1 - 2)),
                       RF + 0.012, rng.uniform(1.6, 3.0), rng.uniform(1.4, 2.6), rng.uniform(0, 3.1),
                       mat="PPuddle" if k % 2 else "PDecal")
    walkway(rng, UF)


def racking(x, ya, yb, z0, rng):
    """Pallet racking along the hall's east side: blue uprights, orange beams at three levels, pallets on it."""
    for y in (ya, (ya + yb) / 2, yb):
        for dx in (-0.55, 0.55):
            box("PPanelBlue", x + dx - 0.05, y - 0.05, z0, x + dx + 0.05, y + 0.05, z0 + 4.6, name="st_rack_up",
                phys="metal_heavy")
    for zz in (1.5, 3.0, 4.5):
        for dx in (-0.55, 0.55):
            K.palette_box("orange", (x + dx, (ya + yb) / 2, z0 + zz - 0.12), (0.1, yb - ya, 0.12))
        box("PBoard", x - 0.6, ya, z0 + zz - 0.02, x + 0.6, yb, z0 + zz, name="st_rack_deck", phys="wood_thin")
    for k in range(4):
        y = ya + 0.8 + k * (yb - ya - 1.6) / 3
        lvl = [0.0, 1.5, 3.0][k % 3]
        prop("pallet_empty", x, y, z0 + lvl, yaw=90.0)
        if rng.random() < 0.7:
            prop("box_stack", x, y, z0 + lvl + 0.17, yaw=rng.uniform(-8, 8))


def walkway(rng, UF):
    """The external gallery along the block's west face at +3.6: grating deck on brackets and posts in A5, a
    railing on its open side and across its south end, and the straight stair down to the north lane."""
    x0, x1 = 1187.2, BX0
    box("PSteel", x0, BY0, UF - 0.12, x1, BY1, UF, name="st_walkway", phys="sheet_metal", visual=False)
    hquad("PGrating", x0, BY0, x1, BY1, UF + 0.003)
    hquad("PSteel", x0, BY0, x1, BY1, UF - 0.12, up=False)
    box("PSteel", x0, BY0, UF - 0.3, x0 + 0.12, BY1, UF, collide=False)
    for y in np.arange(BY0 + 2.0, BY1, 4.0):
        box("PSteel", x0 + 0.06, y - 0.08, Y, x0 + 0.22, y + 0.08, UF - 0.12, name="st_walkway_post",
            phys="metal_heavy")
        g.beam("PSteel", (x0 + 0.1, y, UF - 0.3), (x1, y, UF - 0.3), 0.1, 0.18, collide=False)
        g.beam("PSteel", (x0 + 0.14, y, UF - 1.2), (x1, y, UF - 0.32), 0.06, 0.08, collide=False)
    rail((x0 + 0.05, BY0 + 0.05), (x0 + 0.05, BY1), UF, name="st_walkway_rail")
    rail((x0 + 0.05, BY0 + 0.05), (x1, BY0 + 0.05), UF, name="st_walkway_rail")
    stair("st_extstair", x0, BY1, x1, BY1 + 8.0, Y, UF, "-y")
    for k in range(9):
        z = Y + (UF - Y) * k / 8
        y = BY1 + 8.0 - 8.0 * k / 8
        K.tube("PGalv", [(x0 + 0.05, y, z), (x0 + 0.05, y, z + 1.0)], 0.024, 6)
    K.tube("PGalv", [(x0 + 0.05, BY1 + 8.0, Y + 1.0), (x0 + 0.05, BY1, UF + 1.0)], 0.022, 6)
    for k in range(3):
        y = BY1 + 2.0 + k * 2.5
        box("PSteel", x0 + 0.1, y - 0.07, Y, x0 + 0.24, y + 0.07, Y + (UF - Y) * (BY1 + 8.0 - y) / 8.0 - 0.25,
            name="st_extstair_post", phys="metal_heavy")


# ------------------------------------------------------------------ the covered loading bay
CANOPY = (1186.0, 794.0, 1209.0, BY0)                  # the loading bay's canopy (x0, y0, x1, y1)
CANOPY_TOP = 5.5                                        # its walkable top above the yard
DOCK_Y0 = 802.5


def loading_bay(rng):
    HALL = Y + 1.2
    # the dock along the block's south face: bumpers, leveller plates, a hazard edge
    box("PConcrete", BX0, DOCK_Y0, Y - 0.3, BX1, BY0, HALL, name="st_dock")
    for x in (1191.0, 1195.0, 1200.0, 1204.0):
        K.palette_box("rubber", (x, DOCK_Y0 - 0.06, HALL - 0.62), (0.3, 0.14, 0.5))
    K.palette_box("hazard", ((BX0 + BX1) / 2, DOCK_Y0 + 0.06, HALL - 0.002), (BX1 - BX0, 0.12, 0.008))
    for x in (1193.0, 1202.0):
        box("PSteel", x - 1.4, DOCK_Y0 + 0.4, HALL, x + 1.4, BY0, HALL + 0.02, collide=False)
    stair("st_dock_steps", 1186.95, DOCK_Y0 + 0.1, BX0, BY0 - 0.1, Y, HALL, "+x", mat="PConcrete")
    stair("st_dock_ramp", BX1, DOCK_Y0 + 0.1, BX1 + 6.0, BY0 - 0.1, Y, HALL, "-x", mat="PConcrete", steps=False)
    # the canopy on three columns, its fascia and beams, lamps under it
    x0, y0, x1, y1 = CANOPY
    zt = Y + CANOPY_TOP
    box("PSteel", x0, y0, zt - 0.25, x1, y1, zt, name="st_canopy", phys="sheet_metal", visual=False)
    hquad("PRoofSheet", x0, y0, x1, y1, zt, uv_swap=True)
    hquad("PSteel", x0, y0, x1, y1, zt - 0.25, up=False)
    box("STeal", x0 - 0.04, y0 - 0.04, zt - 0.34, x1 + 0.04, y0, zt + 0.06, collide=False)
    box("STeal", x0 - 0.04, y0, zt - 0.34, x0, y1, zt + 0.06, collide=False)
    box("STeal", x1, y0, zt - 0.34, x1 + 0.04, y1, zt + 0.06, collide=False)
    box("STeal", x0, y1 - 0.04, zt - 0.34, BX0, y1, zt + 0.06, collide=False)
    for x in (1186.4, 1197.5, 1208.6):
        box("PSteel", x - 0.15, y0 + 0.25, Y, x + 0.15, y0 + 0.55, zt - 0.25, name="st_canopy_col", phys="metal_heavy")
        box("PConcrete", x - 0.3, y0 + 0.1, Y - 0.1, x + 0.3, y0 + 0.7, Y + 0.25, name="st_canopy_foot")
        g.beam("PSteel", (x, y0 + 0.4, zt - 0.6), (x, y1, zt - 0.6), 0.16, 0.35, collide=False)
    g.beam("PSteel", (x0, y0 + 0.4, zt - 0.6), (x1, y0 + 0.4, zt - 0.6), 0.2, 0.35, collide=False)
    for x in (1192.0, 1202.0):
        prop("wall_lantern", x, BY0 - 0.02, HALL + 3.2, front=(0, -1))
    # the box truck backed up to the open dock door (its rear at the dock face)
    prop("moving_truck", 1193.0, DOCK_Y0 - 0.05 - 6.52, Y, yaw=0.0)


# ------------------------------------------------------------------ the office and reception
OFFICE = (1119.0, 762.0, 1137.0, 774.0)


def office(rng):
    x0, y0, x1, y1 = OFFICE
    FL0, CEIL, RFZ = Y + 0.15, Y + 3.0, Y + 3.6
    t = 0.25
    box("PConcrete", x0, y0, Y - 0.3, x1, y1, FL0, name="st_off_floor")
    hquad("PTile", x0 + t, y0 + t, x1 - t, y1 - t, FL0 + 0.004)
    box("PConcrete", x0, y0, RFZ - 0.25, x1, y1, RFZ, name="st_off_roof")
    hquad("PRoof", x0, y0, x1, y1, RFZ + 0.004)
    FS, FE, FN, FW = Face(y0, "x", 1), Face(x1, "y", -1), Face(y1, "x", -1), Face(x0, "y", 1)
    ops = dict(
        s=[(1120.6, 1123.0, FL0 + 1.0, FL0 + 2.1), (1126.0, 1126.8, FL0 + 1.6, FL0 + 2.1)],
        e=[(767.0, 768.4, FL0, FL0 + 2.2), (769.2, 773.0, FL0 + 0.8, FL0 + 2.4)],
        n=[(1120.6, 1123.4, FL0 + 1.0, FL0 + 2.2), (1125.8, 1126.9, FL0, FL0 + 2.1), (1130.0, 1135.0, FL0 + 1.0, FL0 + 2.2)],
        w=[(770.2, 771.6, FL0 + 1.1, FL0 + 2.1)])
    for F, a, b, k in ((FS, x0, x1, "s"), (FE, y0 + t, y1 - t, "e"), (FN, x0, x1, "n"), (FW, y0 + t, y1 - t, "w")):
        banded_wall(F, a, b, Y - 0.3, Y + 1.0, RFZ - 0.25, ops[k], f"st_off_{k}", t=t)
        ia, ib = (x0 + t, x1 - t) if k in ("s", "n") else (y0 + t, y1 - t)
        wall(F, ia, ib, t, t + 0.012, FL0, CEIL, ops[k], "PPlaster", "st_off_lining", collide=False)
        aa, bb = (x0, x1) if k in ("s", "n") else (y0, y1)
        F.box("STeal", aa - 0.04, bb + 0.04, -0.05, t + 0.02, RFZ - 0.25, RFZ + 0.15, collide=False)
        strip(F, aa, bb, -0.04, 0.0, Y + 1.0, Y + 1.06, ops[k], "STeal")
        for o in ops[k]:
            if o[2] <= FL0 + 0.01:
                doorway(F, o[0], o[1], o[2], o[3], rng, t_wall=t, leaf="STeal" if k == "n" else None)
            else:
                window(F, o[0], o[1], o[2], o[3], rng, t_wall=t, bars=k == "s", glass_p=0.6)
        K.wall_streaks(F.pt(aa, 0.0), F.pt(bb, 0.0), -F.n, RFZ - 0.1, rng, h=(0.8, 1.6))
        if k in ("s", "w"):
            K.wall_grime(F.pt(aa, 0.0), F.pt(bb, 0.0), -F.n, Y, 0.8)
    # the glass front door, ajar, and its canopy
    K.door_leaf(FE.pt(0.0, t / 2), FE.d, -FE.n, t, 767.0, 768.4, FL0, FL0 + 2.2, rng, mat="Glass", swing=0.5)
    FE.box("STeal", 766.4, 769.0, -1.2, 0.0, FL0 + 2.6, FL0 + 2.72, collide=False)
    K.sign(FE.pt(767.7, -0.02), -FE.n, 2.0, 0.45, FL0 + 2.75, 1)
    K.sign(FS.pt(1128.0, 0.6), -FS.n, 7.0, 1.1, RFZ + 0.25, 1, posts=0.3)
    # partitions (drywall: bullets pass) with framed doors, the ceiling, lights
    P = "PPlaster"
    inner = [
        (Face(1125.0, "y", 1), y0 + t, y1 - t, [(766.0, 766.9), (771.0, 771.9)]),
        (Face(1128.0, "y", 1), y0 + t, y1 - t, [(770.2, 771.2)]),
        (Face(765.4, "x", 1), 1125.0, 1128.0, [(1126.0, 1126.8)]),
        (Face(768.6, "x", 1), x0 + t, 1125.0, []),
    ]
    for F, a, b, doors in inner:
        wall(F, a, b, -0.05, 0.05, FL0, CEIL, [(s0, s1, FL0, FL0 + 2.1) for s0, s1 in doors], P, "st_off_part",
             phys="drywall")
        for s0, s1 in doors:
            K.frame_opening(F.pt(0.0, 0.0), F.d, -F.n, 0.1, s0, s1, FL0, FL0 + 2.1, True, rng)
            K.door_leaf(F.pt(0.0, 0.0), F.d, -F.n, 0.1, s0, s1, FL0, FL0 + 2.1, rng, mat="PBoard")
    hquad("PCeiling", x0 + t, y0 + t, x1 - t, y1 - t, CEIL, up=False)
    for x, y in ((1122.1, 771.2), (1122.1, 765.4), (1132.4, 771.0), (1132.4, 765.0), (1126.5, 770.0)):
        prop("led_panel", x, y, CEIL, yaw=0.0)
    # the west wall's ladder and the condenser beside it (the way up: onto the condenser, then a jump and a
    # mantle), roof plant
    ladder(FW, 772.6, Y, RFZ, name="st_off_ladder")
    prop("heat_pump", x0 - 0.62, 770.0, Y, front=(-1, 0))
    prop("heat_pump", 1133.0, y1 - 1.6, RFZ, front=(0, 1))
    K.tube("PGalv", [(1124.0, 768.0, RFZ), (1124.0, 768.0, RFZ + 1.2)], 0.08, 8, cap=True)
    for k in range(3):
        K.ground_decal("puddle", (rng.uniform(x0 + 2, x1 - 2), rng.uniform(y0 + 2, y1 - 2)), RFZ + 0.012,
                       rng.uniform(1.5, 2.6), rng.uniform(1.2, 2.0), rng.uniform(0, 3.1), mat="PPuddle")
    prop("wall_lantern", x1 + 0.02, 769.0, FL0 + 2.4, front=(1, 0))
    prop("wall_lantern", 1126.35, y1 + 0.02, FL0 + 2.4, front=(0, 1))


# ------------------------------------------------------------------ the vehicle canopy (RV and van bays)
VCANOPY = (1081.0, 762.0, 1115.0, 774.0)


def vehicle_canopy(rng):
    x0, y0, x1, y1 = VCANOPY
    zt = Y + 4.2
    box("SSheet", x0, y0, Y - 0.2, x1, y0 + 0.06, zt - 0.2, name="st_vc_back", phys="sheet_metal")
    box("PSteel", x0, y0, zt - 0.2, x1, y1 + 0.2, zt, name="st_vc_roof", phys="sheet_metal", visual=False)
    hquad("PRoofSheet", x0, y0, x1, y1 + 0.2, zt)
    hquad("PSteel", x0, y0, x1, y1 + 0.2, zt - 0.2, up=False)
    box("STeal", x0 - 0.04, y1 + 0.2, zt - 0.3, x1 + 0.04, y1 + 0.24, zt + 0.05, collide=False)
    for x in (x0 - 0.04, x1):
        box("STeal", x, y0, zt - 0.3, x + 0.04, y1 + 0.2, zt + 0.05, collide=False)
    cols = (1081.4, 1089.9, 1098.4, 1106.9, 1114.6)
    for x in cols:
        box("PSteel", x - 0.12, y1 - 0.5, Y, x + 0.12, y1 - 0.26, zt - 0.2, name="st_vc_col", phys="metal_heavy")
        g.beam("PSteel", (x, y0 + 0.06, zt - 0.45), (x, y1 + 0.2, zt - 0.45), 0.12, 0.25, collide=False)
    g.beam("PSteel", (x0, y1 - 0.38, zt - 0.45), (x1, y1 - 0.38, zt - 0.45), 0.16, 0.25, collide=False)
    hquad("PYard", x0, y0 + 0.06, x1, y1, Y + 0.022)
    for x in cols[1:-1]:
        K.palette_box("yellow", (x, (y0 + y1) / 2, Y + 0.022), (0.1, y1 - y0 - 1.2, 0.005))
    K.ground_decal("oil", (1102.6, 768.0), Y + 0.03, 2.4, 3.4, 1.57)
    K.ground_decal("oil", (1094.0, 766.5), Y + 0.03, 1.6, 2.0, 1.5)
    K.wall_streaks((x0, y0 + 0.06), (x1, y0 + 0.06), (0, 1), zt - 0.2, rng)
    # a pallet stack by the middle column: the way onto the canopy roof without a jetpack
    pallet_stack(1098.4, y1 + 0.75, 90.0, 1.55, rng)


# ------------------------------------------------------------------ the gate
def gate(rng):
    zg = float(g.T.z(1145.5, 762.0))
    for x in (1140.75, 1150.25):
        z = float(g.T.z(x, 762.0))
        box("SRender", x - 0.25, 761.75, z - 0.3, x + 0.25, 762.25, z + 2.8, name="st_gatepost")
        box("STeal", x - 0.3, 761.7, z + 2.8, x + 0.3, 762.3, z + 2.88, collide=False)
    # the sliding leaf run two-thirds open, off its track (one end down)
    a, b = np.array([1147.25, 762.55]), np.array([1156.25, 762.55])
    za, zb = float(g.T.z(*a)) + 0.03, float(g.T.z(*b)) - 0.08
    for zz in (0.1, 1.15, 2.2):
        K.tube("PFence", [(a[0], a[1], za + zz), (b[0], b[1], zb + zz)], 0.04, 6)
    K.tube("PFence", [(a[0], a[1], za + 0.1), (b[0], b[1], zb + 2.2)], 0.03, 6)
    for x in np.arange(a[0] + 0.1, b[0], 0.18):
        z = za + (zb - za) * (x - a[0]) / (b[0] - a[0])
        box("PFence", x - 0.03, a[1] - 0.01, z + 0.1, x + 0.03, a[1] + 0.01, z + 2.35, collide=False)
    pts = [(p[0], p[1] + dy, z + dz) for p, z in ((a, za), (b, zb)) for dy in (-0.1, 0.1) for dz in (0.0, 2.3)]
    g.emit_hull("PFence", pts, name="st_gate_leaf", kind="player_clip", visual=False)
    for x in (1151.0, 1155.5):
        box("PGalv", x - 0.15, 762.75, float(g.T.z(x, 762.75)), x + 0.15, 763.05, float(g.T.z(x, 762.75)) + 0.25,
            collide=False)
    # the island between the lanes: kerbs, the kiosk, the keypad, the barrier
    zi = float(g.T.z(1143.5, 766.0))
    box("Kerb", 1142.5, 766.0, zi - 0.3, 1144.5, 778.0, max(zi, Y) + 0.15, name="st_island")
    zt = max(zi, Y) + 0.15
    hquad("PYard", 1142.55, 766.05, 1144.45, 777.95, zt + 0.004)
    box("SRender", 1142.7, 771.0, zt, 1144.3, 773.0, zt + 2.45, name="st_kiosk")
    box("STeal", 1142.55, 770.85, zt + 2.45, 1144.45, 773.15, zt + 2.6, name="st_kiosk_roof")
    for nn, xx in ((-1, 1142.7), (1, 1144.3)):
        Fk = Face(xx, "y", -nn)
        Fk.box("SVoid", 771.4, 772.6, -0.01, 0.02, zt + 1.0, zt + 2.0, collide=False)
        K.frame_opening(Fk.pt(0.0, 0.05), Fk.d, -Fk.n, 0.1, 771.4, 772.6, zt + 1.0, zt + 2.0, False, rng)
    box("PGalv", 1143.45, 766.5, zt, 1143.55, 766.6, zt + 1.05, collide=False)
    K.palette_box("grey", (1143.5, 766.48, zt + 1.0), (0.28, 0.16, 0.36))
    prop("boom_barrier", 1143.5, 777.4, zt, front=(0, -1))
    # the sign at the road, the gate camera
    K.sign((1155.0, 758.0), (0, -1), 3.4, 1.3, float(g.T.z(1155.0, 758.0)) + 1.7, 1, posts=1.7)
    cctv(1139.6, 763.2, -40.0)
    g.REPORT.setdefault("storage_gate_z", round(zg, 3))


def cctv(x, y, yaw_deg):
    """A CCTV camera on a pole (6 m): pole, arm, camera housing; collision a thin pole (no standing on it)."""
    z = float(g.T.z(x, y))
    K.tube("PGalv", [(x, y, z), (x, y, z + 6.0)], 0.07, 8, cap=True)
    a = math.radians(yaw_deg)
    d = np.array([math.cos(a), math.sin(a)])
    q = np.array([x, y]) + d * 0.7
    K.tube("PGalv", [(x, y, z + 5.7), (q[0], q[1], z + 5.7)], 0.03, 6)
    K.palette_box("white", (q[0], q[1], z + 5.45), (0.22, 0.22, 0.24), a)
    K.palette_box("black", (q[0] + d[0] * 0.13, q[1] + d[1] * 0.13, z + 5.5), (0.06, 0.14, 0.12), a)
    box("PGalv", x - 0.08, y - 0.08, z, x + 0.08, y + 0.08, z + 6.0, name="st_cctv", phys="metal_heavy")


# ------------------------------------------------------------------ the palisade, its gates and breaches
GATES = {gt["id"]: gt for gt in PLAN["gates"]}


def fence_runs():
    """The fence's straight runs ((x, y) a, b) between the gates, breaches, the office and the canopy's back."""
    S = [(1077.0, 1081.0), (1115.0, 1119.0), (1137.0, 1140.5), (1150.5, 1217.0)]
    N = [(1077.0, 1084.0), (1090.0, 1180.5), (1185.5, 1217.0)]
    W = [(762.0, 830.5), (835.5, 890.0)]
    E = [(762.0, 865.5), (870.5, 890.0)]
    runs = [((a, Y0), (b, Y0)) for a, b in S] + [((a, Y1), (b, Y1)) for a, b in N]
    runs += [((X0, a), (X0, b)) for a, b in W] + [((X1, a), (X1, b)) for a, b in E]
    return runs


def fence(rng):
    for a, b in fence_runs():
        a, b = np.asarray(a, float), np.asarray(b, float)
        L = float(np.linalg.norm(b - a))
        d = (b - a) / L
        n = max(1, int(round(L / 2.5)))
        zs = []
        for k in range(n + 1):
            p = a + d * (L * k / n)
            zs.append(float(g.T.z(*p)))
        for k in range(n):
            p0, p1 = a + d * (L * k / n), a + d * (L * (k + 1) / n)
            z0, z1 = zs[k], zs[k + 1]
            box("PFence", p0[0] - 0.05, p0[1] - 0.05, z0 - 0.3, p0[0] + 0.05, p0[1] + 0.05, z0 + 2.5, collide=False)
            for zz in (0.3, 2.15):
                g.beam("PFence", (p0[0], p0[1], z0 + zz), (p1[0], p1[1], z1 + zz), 0.05, 0.07, collide=False)
            ln = float(np.linalg.norm(p1 - p0))
            for s in np.arange(0.12, ln, 0.22):
                p = p0 + d * s
                z = z0 + (z1 - z0) * s / ln
                g.emit_box("PFence", (p[0], p[1], z), (0.07, 0.02, 2.4), math.atan2(d[1], d[0]), collide=False)
        pe = b
        box("PFence", pe[0] - 0.05, pe[1] - 0.05, zs[-1] - 0.3, pe[0] + 0.05, pe[1] + 0.05, zs[-1] + 2.5, collide=False)
        # the clip: per run where the ground is level, per bay where it is not (it never stands taller than the fence)
        if max(zs) - min(zs) < 0.1:
            seg("PFence", a, b, min(zs) - 0.3, max(zs) + 2.5, 0.12, name="st_fence", kind="player_clip", visual=False)
        else:
            for k in range(n):
                p0, p1 = a + d * (L * k / n), a + d * (L * (k + 1) / n)
                seg("PFence", p0, p1, min(zs[k], zs[k + 1]) - 0.3, max(zs[k], zs[k + 1]) + 2.5, 0.12, name="st_fence",
                    kind="player_clip", visual=False)
    # the rear gate: two posts, one leaf hanging open outward, the other shut
    for x in (1084.0, 1090.0):
        z = float(g.T.z(x, Y1))
        box("PFence", x - 0.08, Y1 - 0.08, z - 0.3, x + 0.08, Y1 + 0.08, z + 2.6, name="st_reargate_post",
            phys="metal_heavy")
    gate_leaf(np.array([1084.0, Y1]), math.radians(100.0), 2.9, rng, clip=True)
    gate_leaf(np.array([1090.0, Y1]), math.radians(180.0), 2.9, rng, clip=True)
    breaches(rng)


def gate_leaf(hinge, ang, w, rng, clip=True):
    d = np.array([math.cos(ang), math.sin(ang)])
    b = hinge + d * w
    za = float(g.T.z(*hinge))
    zb = float(g.T.z(*b))
    z = min(za, zb)
    for zz in (0.15, 1.2, 2.25):
        K.tube("PFence", [(hinge[0], hinge[1], z + zz), (b[0], b[1], z + zz)], 0.035, 6)
    for s in np.arange(0.1, w, 0.18):
        p = hinge + d * s
        g.emit_box("PFence", (p[0], p[1], z + 0.15), (0.06, 0.02, 2.25), ang, collide=False)
    if clip:
        seg("PFence", hinge, b, z, z + 2.4, 0.12, name="st_gate_leaf", kind="player_clip", visual=False)


def breaches(rng):
    """B1 east: two panels cut and folded back; B2 west: an SUV rammed through, a panel flattened under it; B3
    north: the bank slipped and three panels lie down the slope."""
    # B1: swung 70 degrees inward about the gap's edges (catalog palisade panels, their own collision)
    c = np.array([X1, 868.0])
    d = np.array([0.0, 1.0])
    n_in = np.array([-1.0, 0.0])
    for sgn in (-1, 1):
        hinge = c + d * sgn * 2.55
        ang = math.radians(70.0)
        dirv = math.cos(ang) * (-sgn * d) + math.sin(ang) * n_in
        q = hinge + dirv * 1.45
        prop("palisade_fence_panel", q[0], q[1], float(g.T.z(*q)), yaw=math.degrees(math.atan2(dirv[1], dirv[0])))
    # B2: the SUV, nose in the west lane, a panel flat under its front wheels, another bent out
    prop("suv_car_slate", X0 + 1.3, 833.6, Y, yaw=62.0)
    prop("palisade_fence_panel", X0 - 0.2, 832.4, float(g.T.z(X0 - 0.2, 832.4)) + 0.02, yaw=90.0, tilt=(-88.0, 0.0))
    # B3: three panels lying down the bank to the north
    for k, sx in enumerate((-1.6, 0.0, 1.7)):
        q = np.array([1183.0 + sx, Y1 + 1.3 + 0.3 * k])
        prop("palisade_fence_panel", q[0], q[1], float(g.T.z(*q)) + 0.05, yaw=4.0 * (k - 1), tilt=(-80.0, 0.0))


# ------------------------------------------------------------------ the ground
def rects_from_mask(mask, res, x0, y0):
    """Greedy rectangles covering the True cells of a mask (rows = y): merge runs per row, then equal runs down."""
    out = []
    ny, nx = mask.shape
    open_runs = {}
    for j in range(ny + 1):
        runs = []
        if j < ny:
            row = mask[j]
            i = 0
            while i < nx:
                if row[i]:
                    k = i
                    while k < nx and row[k]:
                        k += 1
                    runs.append((i, k))
                    i = k
                else:
                    i += 1
        nxt = {}
        for r in runs:
            if r in open_runs:
                nxt[r] = open_runs.pop(r)
            else:
                nxt[r] = j
        for (i0, i1), j0 in open_runs.items():
            out.append((x0 + i0 * res, y0 + j0 * res, x0 + i1 * res, y0 + j * res))
        open_runs = nxt
    return out


def ground(rng):
    res = 0.5
    nx, ny = int(round((X1 - X0) / res)), int(round((Y1 - Y0) / res))
    xs = X0 + (np.arange(nx) + 0.5) * res
    ys = Y0 + (np.arange(ny) + 0.5) * res
    GX, GY = np.meshgrid(xs, ys)
    free = np.ones((ny, nx), bool)

    def cut(r):
        free[(GX > r[0]) & (GX < r[2]) & (GY > r[1]) & (GY < r[3])] = False

    aprons = []
    for r in RW["rows"]:
        x0 = r["x0"]
        x1 = x0 + ROW_W
        cut((x0 - 0.65, ROW_Y0 - 0.65, x1 + 0.65, ROW_Y1 + 0.65))
        aprons += [(x0 - 0.65, ROW_Y0 - 0.65, x0 + PIER_T[0], ROW_Y1 + 0.65),
                   (x1 - PIER_T[0], ROW_Y0 - 0.65, x1 + 0.65, ROW_Y1 + 0.65),
                   (x0 + PIER_T[0], ROW_Y0 - 0.65, x1 - PIER_T[0], ROW_Y0 + PIER_T[0]),
                   (x0 + PIER_T[0], ROW_Y1 - PIER_T[0], x1 - PIER_T[0], ROW_Y1 + 0.65)]
    for r in ((BX0, BY0, BX1, BY1), OFFICE, (VCANOPY[0], VCANOPY[1], VCANOPY[2], VCANOPY[3] + 0.25),
              (1136.0, Y0, 1154.0, 772.0), (BX0, DOCK_Y0, BX1, BY0)):
        cut(r)
    edge = (GX - X0 < 1.6) | (X1 - GX < 1.6) | (GY - Y0 < 1.6) | (Y1 - GY < 1.6)
    gravel = free & edge
    asph = free & ~edge
    za = Y + 0.02
    for r in rects_from_mask(asph, res, X0, Y0):
        hquad("PAsphalt", *r, za)
    for r in rects_from_mask(gravel, res, X0, Y0):
        hquad("PGravel", *r, za + 0.001)
    for r in aprons:
        hquad("PYard", *r, za + 0.002)
    # the gate apron follows the ground (the road bed rises through the gate): a 1 m grid from the road's end
    gx = np.arange(1136.0, 1154.01, 1.0)
    gy = np.arange(757.6, 772.01, 1.0)
    for i in range(len(gx) - 1):
        for j in range(len(gy) - 1):
            q = [(gx[i], gy[j]), (gx[i + 1], gy[j]), (gx[i + 1], gy[j + 1]), (gx[i], gy[j + 1])]
            P = [(x, y, float(g.T.z(x, y)) + 0.025) for x, y in q]
            nrm = K.unit(np.cross(np.subtract(P[1], P[0]), np.subtract(P[3], P[0])))
            quad("PAsphalt", P, [(x / 4.0, y / 4.0) for x, y in q], nrm)
    # weathering: cracks, patches, oil, puddles and leaves on the asphalt, weeds along the edges
    rects = rects_from_mask(asph, res, X0, Y0)
    area = [(r[2] - r[0]) * (r[3] - r[1]) for r in rects]
    p = np.array(area) / sum(area)
    for k in range(150):
        r = rects[int(rng.choice(len(rects), p=p))]
        if r[2] - r[0] < 2.0 or r[3] - r[1] < 2.0:
            continue
        c = (rng.uniform(r[0] + 1.0, r[2] - 1.0), rng.uniform(r[1] + 1.0, r[3] - 1.0))
        kind = ["crack", "crack", "crack", "patch", "oil", "litter", "puddle"][k % 7]
        w = rng.uniform(1.4, 3.2)
        K.ground_decal(kind, c, za + 0.008 + 0.0005 * (k % 5), min(w, r[2] - r[0]), min(rng.uniform(1.4, 3.4), r[3] - r[1]),
                       rng.uniform(0, 3.1), mat="PPuddle" if kind == "puddle" else "PDecal")
    zt = lambda x, y: za + 0.012                                     # noqa: E731
    K.track_decal("tyres", [(1146.5, 772.0), (1146.0, 785.0), (1143.5, 797.0), (1143.0, 830.0)], 3.4, zt)
    K.track_decal("tyres", [(1146.0, 784.0), (1165.0, 790.0), (1185.0, 792.0), (1193.0, 794.0)], 3.4, zt)
    for r in RW["rows"]:
        x0 = r["x0"]
        for xx in (x0 - 0.68, x0 + ROW_W + 0.68):
            K.weeds_along([(xx, ROW_Y0), (xx, ROW_Y1)], 1.1, rng, lambda x, y: za, h=(0.2, 0.55), p=0.6)
        for yy in (ROW_Y0 - 0.68, ROW_Y1 + 0.68):
            K.weeds_along([(x0, yy), (x0 + ROW_W, yy)], 0.9, rng, lambda x, y: za, h=(0.2, 0.6), p=0.7)
    for a, b in fence_runs():
        a, b = np.asarray(a, float), np.asarray(b, float)
        if abs(a[1] - b[1]) < 1e-6:
            off = np.array([0.0, 0.8 if a[1] == Y0 else -0.8])
        else:
            off = np.array([0.8 if a[0] == X0 else -0.8, 0.0])
        K.weeds_along([a + off, b + off], 0.6, rng, g.T.z, h=(0.3, 1.0), p=0.9,
                      kinds=["grass", "grass2", "grass3", "dry", "dry2", "seed", "seed2", "thistle", "rosette2"])
    K.weeds_along([(BX0 - 0.15, BY0 + 0.5), (BX0 - 0.15, BY1)], 0.8, rng, lambda x, y: za, h=(0.3, 0.8), p=0.7)
    K.weeds_along([(BX1 + 0.15, BY0 + 0.5), (BX1 + 0.15, BY1)], 0.8, rng, lambda x, y: za, h=(0.3, 0.8), p=0.7)
    for cx, cy in ((1210.0, 884.0), (1080.0, 886.0), (1213.0, 768.0), (1172.0, 886.0), (1080.0, 800.0)):
        K.weeds_patch(cx, cy, 2.5, 14, rng, lambda x, y: za)
    # the dock's keep-clear hatch, the gate lane's centre dashes
    for k in range(9):
        K.palette_box("hazard", (1191.0 + k * 2.0, 800.0, za + 0.004), (0.25, 4.0, 0.004), math.radians(35))
    for yy in np.arange(774.0, 796.0, 3.0):
        K.palette_box("white", (1145.0, yy, za + 0.004), (0.12, 1.5, 0.004))


# ------------------------------------------------------------------ lights
def site_lights(rng):
    for x, y, arm in ((1098.4, 796.4, 90.0), (1138.4, 796.4, 90.0), (1178.4, 796.4, 90.0), (1118.4, 879.8, -90.0),
                      (1158.4, 879.8, -90.0), (1083.0, 850.0, 0.0), (1213.0, 830.0, 180.0)):
        prop("street_lamp", x, y, Y, yaw=arm)
    for y in np.arange(BY0 + 6.0, BY1, 12.0):
        prop("wall_lantern", BX0 - 0.02, y, Y + 3.6 + 2.4, front=(-1, 0))
    # steel bollards guarding the rows' corners at the apron, leaf litter blown into the door bays
    for r in RW["rows"]:
        for x in (r["x0"] - 0.35, r["x0"] + ROW_W + 0.35):
            prop("bollard_steel", x, ROW_Y0 - 0.35, Y)
    for k in range(40):
        rid = RW["rows"][k % 5]
        fk = "W" if (k // 5) % 2 else "E"
        F = Face(rid["x0"] if fk == "W" else rid["x0"] + ROW_W, "y", 1 if fk == "W" else -1)
        s = rng.uniform(ROW_Y0 + 5, ROW_Y1 - 5)
        c = F.pt(s, -0.4)
        K.ground_decal("litter", c, Y + 0.035, rng.uniform(0.8, 1.4), rng.uniform(1.2, 2.2), math.radians(90.0))
    for x, y, a in ((1078.5, 888.5, -45.0), (1215.5, 763.5, 135.0), (1215.5, 888.5, -135.0)):
        cctv(x, y, a)


# ------------------------------------------------------------------ interiors and loot
TABLES = dict(L1="storage_common", L2="storage_household", L3="storage_valuable", L4="storage_locked")


def uput(F, s, t, pid, z, face="out", spin=0.0, **kw):
    """A catalog prop in a unit (face frame F): its front toward the door ('out'), the back ('in'), along the face
    ('left' = +s, 'right' = -s), turned a further `spin` degrees."""
    p = F.pt(s, t)
    fr = dict(out=-F.n, inside=F.n, left=F.d, right=-F.d)[face]
    yaw = math.degrees(math.atan2(fr[0], -fr[1])) + spin
    return prop(pid, p[0], p[1], z, yaw=yaw, **kw)


def spot(sid, rec, tier, table=None, note="", locked=False):
    """A loot spot at a container (a lootable catalog prop already placed) or at a bare position (x, y, z)."""
    if isinstance(rec, dict):
        pos, cid, locked = rec["position"], rec["id"], rec.get("locked", locked)
    else:
        pos, cid = list(rec), None
    SPOTS.append(dict(id=sid, position=[round(float(v), 2) for v in pos], loot_table=table or TABLES[tier],
                      tier=tier, container_id=cid, locked=locked, note=note))


def box_pile(F, s, t, z, rng, n=2, high=2, kinds=("box_stack",)):
    """Cartons stacked in a unit: n columns along the face, `high` tall."""
    for i in range(n):
        for j in range(high):
            uput(F, s + (i - (n - 1) / 2) * 1.02 + rng.normal(0, 0.03), t + rng.normal(0, 0.03), kinds[(i + j) % len(kinds)],
                 z + 1.0 * j, spin=rng.normal(0, 5))


def shelving(F, s0, s1, t0, t1, z0, rng, levels=(0.15, 0.75, 1.35, 1.95), top=2.2):
    """Grey steel shelving along a unit wall: uprights, shelves, one collision box (sheet metal)."""
    for s in (s0, s1):
        for t in (t0, t1):
            F.box("PSteel", s - 0.025, s + 0.025, t - 0.025, t + 0.025, z0, z0 + top, collide=False)
    for lv in levels:
        F.box("PGalv", s0, s1, t0, t1, z0 + lv, z0 + lv + 0.03, collide=False)
    F.box("PSteel", s0, s1, t0, t1, z0, z0 + top, name="st_shelving", visual=False, phys="sheet_metal")


def theme(uid, rng):
    """Furnishes one of the plan's open, locked or ajar row units and places its loot container and spot."""
    st, F, s = ROW_FOUND[uid]
    u = UNITS[uid]
    tier = u["tier"]
    z = Y
    sid = f"storage_loot_{uid}"
    note = f"{st}: {u['theme']}"
    if uid == "R1W17":                                   # a contractor's unit
        uput(F, s - 0.1, 3.35, "workbench", z)
        c = uput(F, s - 1.05, 1.5, "tool_chest", z, face="left", lootable=True, cid=f"storage_tool_chest_{uid}")
        uput(F, s + 0.85, 2.1, "gang_box", z, spin=-8)
        uput(F, s + 1.1, 0.9, "jerry_cans", z, spin=20)
        uput(F, s - 1.1, 2.7, "cement_bag_pallet", z, spin=4)
        spot(sid, c, tier, note=note)
    elif uid == "R2E04":                                 # a move-out left half done
        c = uput(F, s - 0.85, 3.4, "wardrobe", z, lootable=True, cid=f"storage_wardrobe_{uid}")
        uput(F, s + 0.85, 3.5, "chest_of_drawers", z, spin=-5)
        uput(F, s + 1.35, 2.2, "mattress", z, face="left", tilt=(78.0, 0.0))
        box_pile(F, s + 0.4, 1.4, z, rng, n=1, high=2)
        uput(F, s - 1.0, 1.7, "tv_old", z, spin=30)
        uput(F, s - 0.2, 0.8, "suitcase", z, face="left", spin=10)
        spot(sid, c, tier, note=note)
    elif uid == "R3W16":                                 # a prepper's stash, under the half door
        shelving(F, s - 1.45, s + 1.45, 3.35, 3.85, z, rng)
        for k, (ds, lv) in enumerate(((-0.95, 0.15), (0.0, 0.15), (0.95, 0.75), (-0.6, 1.35), (0.5, 1.35), (-0.3, 0.75))):
            uput(F, s + ds, 3.6, ["ammo_crate", "ammo_crate", "box_medium", "ammo_crate", "box_medium", "jerry_cans"][k],
                 z + lv + 0.03, spin=rng.normal(0, 4))
        c = uput(F, s - 0.35, 2.3, "weapon_crate", z, spin=6, lootable=True, cid=f"storage_weapon_crate_{uid}")
        uput(F, s - 1.2, 1.1, "jerry_cans", z, face="left")
        uput(F, s + 1.0, 1.6, "cool_box", z, spin=-14)
        uput(F, s + 1.1, 2.6, "box_stack", z, spin=3)
        K.palette_tube("green", [(*F.pt(s + 0.2, 0.75), z + 0.13), (*F.pt(s + 0.85, 0.75), z + 0.13)], 0.13, 10)
        spot(sid, c, tier, table="storage_weapons", note=note)
    elif uid == "R4E09":                                 # an electronics reseller's stock
        c = uput(F, s - 1.0, 3.25, "server_rack_open", z, lootable=True, cid=f"storage_server_rack_{uid}")
        uput(F, s + 0.15, 3.5, "network_cabinet", z)
        for k, t in enumerate((3.45, 2.95, 2.45)):
            uput(F, s + 1.1, t, "pc_tower", z, face="right", spin=rng.normal(0, 6))
        box_pile(F, s + 1.0, 1.3, z, rng, n=1, high=2)
        uput(F, s - 0.4, 1.8, "tv_old", z, spin=-20)
        uput(F, s - 0.9, 1.7, "tv_old", z, spin=15)
        spot(sid, c, tier, table="storage_electronics", note=note)
    elif uid == "R5W03":                                 # a hoarder's unit, boxes to the ceiling
        box_pile(F, s, 3.3, z, rng, n=3, high=2, kinds=("box_stack", "box_stack", "wood_crate"))
        box_pile(F, s - 1.0, 2.25, z, rng, n=1, high=2)
        uput(F, s + 0.9, 2.3, "laundry_basket", z, spin=25)
        uput(F, s + 1.1, 1.5, "suitcase_open", z, spin=-40)
        uput(F, s - 0.2, 1.4, "mattress", z, face="left", spin=8)
        c = uput(F, s + 0.6, 0.9, "duffel_bag", z, spin=33, lootable=True, cid=f"storage_duffel_bag_{uid}")
        spot(sid, c, tier, note=note)
    elif uid == "R5N00":                                 # a classic-car garage (the end unit, 7.6 x 4.2)
        uput(F, s - 0.9, 2.1, "sedan_car_graphite", z, face="left", spin=2)
        uput(F, s + 2.6, 3.5, "workbench", z)
        c = uput(F, s - 2.6, 3.85, "tool_chest", z, lootable=True, cid=f"storage_tool_chest_{uid}")
        uput(F, s + 2.7, 1.1, "tyre_stack", z, spin=5)
        uput(F, s + 0.9, 3.75, "jerry_cans", z, spin=-6)
        spot(sid, c, tier, note=note)
    elif st == "locked":                                 # L4 behind a disc lock (closed until keys / crowbars)
        pid = dict(R1E10="weapon_crate", R3E05="floor_safe", R4W18="weapon_crate")[uid]
        c = uput(F, s - 0.3, 2.7, pid, z, lootable=True, locked=True, cid=f"storage_{pid}_{uid}")
        uput(F, s + 0.9, 3.3, dict(R1E10="box_stack", R3E05="metal_crate", R4W18="ammo_crate")[uid], z, spin=-7)
        spot(sid, c, tier, table="storage_locked", note=note, locked=True)
    elif st == "ajar":                                   # a bag pulled half out under the 0.5 m gap
        pid = "backpack" if tier == "L1" else "duffel_bag"
        c = uput(F, s + rng.uniform(-0.6, 0.6), 0.02, pid, z, face="left", spin=rng.uniform(-25, 25), lootable=True,
                 cid=f"storage_{pid}_{uid}")
        spot(sid, c, tier, note=note)
    elif uid == "R2W08":                                 # a squatter's camp
        uput(F, s + 0.3, 2.7, "mattress", z, face="left", spin=4)
        c = uput(F, s - 1.1, 1.5, "cool_box", z, spin=20, lootable=True, cid=f"storage_cool_box_{uid}")
        uput(F, s - 1.2, 3.4, "gas_bottle", z)
        uput(F, s + 1.0, 1.0, "box_medium_open", z, spin=-30)
        uput(F, s - 0.7, 3.4, "box_small", z, spin=10)
        spot(sid, c, tier, note=note)
    elif st == "looted" and tier is None:
        uput(F, s + rng.uniform(-0.8, 0.8), rng.uniform(1.2, 2.8), "box_medium_open", z, spin=rng.uniform(0, 360))
        if uid == "R1S00":
            K.ground_decal("oil", F.pt(s, 2.2), Y + 0.02, 2.0, 3.6, 0.0)
            uput(F, s + 2.4, 3.2, "tyre_stack", z, spin=8)


def block_theme(uid, rng):
    st, z0, F, s, pitch, depth = BLOCK_FOUND[uid]
    bu = next(b for b in PLAN["block_units"] if b["id"] == uid)
    sid = f"storage_loot_{uid}"
    note = f"{st}: {bu['theme']}"
    if uid == "H0_pharm":                                # pharmacy stock
        c = uput(F, s - 0.55, depth - 0.16, "first_aid_cabinet", z0 + 1.2, lootable=True, cid=f"storage_first_aid_{uid}")
        uput(F, s + 0.55, depth - 0.16, "first_aid_cabinet", z0 + 1.2)
        uput(F, s - 0.3, depth - 1.0, "metal_crate", z0, spin=6)
        box_pile(F, s + 0.5, 1.6, z0, rng, n=1, high=2)
        spot(sid, c, bu["tier"], table="storage_medical", note=note)
    elif uid == "H1_guns":                               # a gun collector's unit off the walkway
        box_pile(F, s - 0.8, 3.0, z0, rng, n=1, high=1)
        c = uput(F, s - 0.8, 3.0, "weapon_case", z0 + 1.0, spin=-4, lootable=True, cid=f"storage_weapon_case_{uid}")
        uput(F, s + 0.6, 3.3, "ammo_crate", z0, spin=8)
        uput(F, s + 0.8, 2.4, "ammo_box", z0, spin=-12)
        uput(F, s + 0.2, 1.4, "ammo_box", z0, spin=30)
        spot(sid, c, bu["tier"], table="storage_weapons", note=note)
    elif uid == "H1_lock":                               # locked (L4)
        c = uput(F, s - 0.3, 4.5, "weapon_crate", z0, lootable=True, locked=True, cid=f"storage_weapon_crate_{uid}")
        uput(F, s + 0.7, 6.7, "floor_safe", z0, spin=-5)
        box_pile(F, s - 0.6, 6.6, z0, rng, n=1, high=2)
        spot(sid, c, bu["tier"], table="storage_locked", note=note, locked=True)
    elif uid == "H0_loot":
        uput(F, s, 1.8, "box_medium_open", z0, spin=40)


def furnish_office(rng):
    FL0 = Y + 0.15
    x0, y0, x1, y1 = OFFICE
    # reception and shop: the counter facing the glass door, the retail shelves, the till
    till = prop("shop_counter", 1131.8, 765.6, FL0, front=(-1, 0), lootable=True, cid="storage_shop_counter_till")
    prop("shop_counter", 1131.8, 767.5, FL0, front=(-1, 0))
    prop("office_chair", 1130.6, 766.4, FL0, yaw=200.0)
    for x in (1133.4, 1134.75):
        prop("shop_shelf", x, 762.25 + 0.7, FL0, front=(0, 1))
    prop("water_cooler", 1129.0, 773.3, FL0, front=(0, -1))
    prop("box_stack", 1136.1, 764.0, FL0, yaw=8.0)
    prop("box_medium_open", 1134.6, 766.4, FL0, yaw=40.0)
    spot("storage_loot_office_till", till, "L1", note="reception: the till")
    # the manager's office: the desk, the key cabinet (the unit keys), the floor safe, filing cabinets
    prop("office_desk", 1121.7, 771.1, FL0, front=(1, 0))
    prop("office_pc", 1121.7, 771.4, FL0 + 0.83, front=(1, 0))
    prop("office_chair", 1120.7, 771.0, FL0, yaw=95.0)
    keys = prop("key_cabinet", 1123.6, 768.6 + 0.05 + 0.09, FL0 + 1.2, front=(0, 1), lootable=True,
                cid="storage_key_cabinet")
    safe = prop("floor_safe", 1119.75, 769.25, FL0, front=(1, 0), lootable=True, cid="storage_floor_safe_office")
    fil = prop("filing_cabinet_4", 1124.5, 773.35, FL0, front=(0, -1), lootable=True, cid="storage_filing_office")
    prop("filing_cabinet_4", 1123.95, 773.35, FL0, front=(0, -1))
    spot("storage_loot_office_keys", keys, "L3", table="storage_keys", note="manager's office: the unit keys")
    spot("storage_loot_office_safe", safe, "L3", table="storage_safe", note="manager's office: the floor safe")
    spot("storage_loot_office_files", fil, "L2", note="manager's office: filing cabinets")
    # the CCTV and staff room: the monitor desk, the recorder cabinet, lockers, a kitchenette
    prop("office_desk_l", 1122.3, 765.4, FL0, front=(0, 1))
    for dx in (-0.5, 0.45):
        prop("office_pc", 1121.9 + dx, 765.2, FL0 + 0.75, front=(0, 1))
    for k in range(4):                                    # the CCTV monitor shelf on the partition (dark screens)
        box("PWinFrame", 1120.3 + k * 0.62, 768.42, FL0 + 1.35, 1120.86 + k * 0.62, 768.55, FL0 + 1.75, collide=False)
        box("PScreen", 1120.34 + k * 0.62, 768.405, FL0 + 1.39, 1120.82 + k * 0.62, 768.42, FL0 + 1.71, collide=False)
    rec = prop("network_cabinet", 1124.45, 763.0, FL0, front=(-1, 0), lootable=True, cid="storage_cctv_recorder")
    lk = prop("locker_bank", 1119.6, 764.0, FL0, front=(1, 0), lootable=True, cid="storage_staff_lockers")
    prop("locker_bank", 1119.6, 765.0, FL0, front=(1, 0))
    prop("kitchen_base", 1124.4, 767.9, FL0, front=(-1, 0))
    prop("kitchen_sink", 1124.4, 766.95, FL0, front=(-1, 0))
    prop("office_chair", 1122.4, 766.6, FL0, yaw=150.0, tilt=(0.0, 85.0))
    spot("storage_loot_office_cctv", rec, "L2", note="CCTV room: the recorder cabinet")
    spot("storage_loot_office_lockers", lk, "L2", note="staff room: lockers")
    prop("toilet", 1127.5, 763.0, FL0, front=(-1, 0))
    prop("printer_copier", 1127.4, 773.0, FL0, front=(0, -1))
    # the shop's padlock wall: a pegboard with rows of padlocks and tape rolls, on the reception's west partition
    F = Face(1128.0 + 0.05, "y", 1)
    F.box("PBoard", 763.4, 765.2, 0.0, 0.03, FL0 + 0.9, FL0 + 2.1, collide=False)
    for r in range(4):
        for c in range(6):
            if rng.random() < 0.8:
                q = F.pt(763.6 + c * 0.28, 0.06)
                K.palette_box(["yellow", "chrome", "yellow", "grey"][(r + c) % 4], (q[0], q[1], FL0 + 1.05 + r * 0.28),
                              (0.05, 0.07, 0.09))
    # fallen ceiling tiles (and the holes they left), a poster frame, cartons
    CEIL = Y + 3.0
    for k in range(5):
        x, y = rng.uniform(x0 + 1.0, x1 - 1.0), rng.uniform(y0 + 1.0, y1 - 1.0)
        box("SVoid", x - 0.3, y - 0.3, CEIL - 0.004, x + 0.3, y + 0.3, CEIL - 0.002, collide=False)
        g.emit_box("PCeiling", (x + rng.normal(0, 0.4), y + rng.normal(0, 0.4), FL0 + 0.01), (0.6, 0.6, 0.015),
                   rng.uniform(0, 3.1), collide=False)
    K.sign((1136.75 - 0.02, 765.0), (-1, 0), 1.2, 0.8, FL0 + 1.3, 0)
    K.sign((1119.25 + 0.27, 766.0), (1, 0), 0.9, 0.6, FL0 + 1.4, 3)
    for k, (x, y) in enumerate(((1129.0, 763.2), (1135.8, 773.0), (1120.4, 773.2))):
        prop(["box_medium", "box_large", "box_medium_open"][k], x, y, FL0, yaw=rng.uniform(0, 360))
    # papers and leaflets on the floors (decals)
    for k in range(10):
        K.ground_decal("litter", (rng.uniform(x0 + 0.8, x1 - 0.8), rng.uniform(y0 + 0.8, y1 - 0.8)), FL0 + 0.012,
                       rng.uniform(0.8, 1.6), rng.uniform(0.8, 1.6), rng.uniform(0, 3.1))


def furnish(rng):
    for uid in sorted(ROW_FOUND):
        if uid in UNITS and (UNITS[uid]["tier"] or UNITS[uid]["state"] == "looted"):
            theme(uid, rng)
    for uid in sorted(BLOCK_FOUND):
        if uid:
            block_theme(uid, rng)
    furnish_office(rng)
    HALL, RF = Y + 1.2, Y + 7.2
    for x in (1193.0, 1201.0):                              # the goods-in hall's high-bay lamps
        for y in (809.0, 813.5):
            prop("pendant_cage", x, y, RF - 0.3 - 0.5, front=(0, -1))
    for k, (x, y) in enumerate(((1196.0, 812.0), (1198.6, 808.4), (1192.8, 811.2))):
        prop(["pallet_empty", "box_stack", "cable_drum"][k], x, y, HALL, yaw=[rng.uniform(0, 360), 12.0, 90.0][k])
    prop("pallet_truck", 1200.9, 811.6, HALL, yaw=78.0)            # left by the racking, its handle up
    prop("cage_trolley", 1191.7, 813.4, HALL, yaw=-12.0)           # at the foot of the stair, half loaded
    prop("box_medium", 1191.75, 813.4, HALL + 0.12, yaw=-8.0)
    prop("pallet_truck", 1197.4, 803.7, HALL, yaw=-95.0)           # on the dock, by the open door
    c = prop("garage_cabinet", 1203.25, 809.6, HALL, front=(-1, 0), lootable=True, cid="storage_garage_cabinet_hall")
    spot("storage_loot_hall", c, "L2", note="goods-in hall: the maintenance cabinet")
    c = prop("gang_box", 1199.8, 804.5, HALL, front=(0, -1), lootable=True, cid="storage_gang_box_dock")
    spot("storage_loot_dock", c, "L2", note="loading dock: a contractor's gang box")
    c = prop("duffel_bag", 1195.1, 803.3, HALL, yaw=25.0, lootable=True, cid="storage_duffel_bag_dock")
    spot("storage_loot_dock_bag", c, "L2", note="unloaded from the box truck")
    c = prop("ammo_crate", 1198.6, 834.0, RF, yaw=80.0, lootable=True, cid="storage_ammo_crate_roof")
    spot("storage_loot_block_roof", c, "L2", note="the block's roof, by the HVAC (exposed)")
    c = prop("backpack", 1133.4, 846.2, Y + ROOF, yaw=140.0, lootable=True, cid="storage_backpack_r3roof")
    spot("storage_loot_r3_roof", c, "L2", note="R3's roof: a lookout's pack (exposed)")


# ------------------------------------------------------------------ cover: the aisle stations, vehicles, spills
CAT = {p["id"]: p for p in json.load(open(os.path.join(HERE, "..", "..", "..", "..", "game", "assets", "props",
                                                       "catalog.json"), encoding="utf-8"))["props"]}


def centred(pid, x, y, z, yaw, **kw):
    """Places a catalog prop so the centre of its collision footprint lands on (x, y) (some props' origins sit off
    their middle, e.g. the moving truck's)."""
    path = os.path.join(HERE, "..", "..", "..", "..", "game", "assets", CAT[pid]["collision"])
    vols = json.load(open(path, encoding="utf-8"))["volumes"]
    lo = np.min([v["aabb"]["min"] for v in vols], axis=0)
    hi = np.max([v["aabb"]["max"] for v in vols], axis=0)
    cx, cy = (lo[0] + hi[0]) / 2, (lo[1] + hi[1]) / 2
    a = math.radians(yaw)
    ox, oy = cx * math.cos(a) - cy * math.sin(a), cx * math.sin(a) + cy * math.cos(a)
    return prop(pid, x - ox, y - oy, z, yaw=yaw, **kw)


def pallet_stack(x, y, yaw, h, rng, z0=None):
    """A stack of wooden pallets, built in the kit (a catalog pallet each would be ~3.5k triangles a stack): per
    pallet three runners and a slatted deck, a little out of line; one collision box (wood)."""
    z0 = Y if z0 is None else z0
    n = max(1, int(round(h / 0.15)))
    a = math.radians(yaw)
    d = np.array([math.cos(a), math.sin(a)])
    for k in range(n):
        z = z0 + 0.15 * k
        j = rng.normal(0, 0.025, 2)
        ja = a + rng.normal(0, 0.03)
        c = np.array([x, y]) + j
        g.emit_box("PWoodDesk", (c[0], c[1], z), (1.1, 0.7, 0.1), ja, collide=False)      # the runners, in shadow
        g.emit_box("PBoard", (c[0], c[1], z + 0.1), (1.2, 0.8, 0.045), ja, collide=False)   # the deck boards
    g.emit_box("PBoard", (x, y, z0), (1.24, 0.84, 0.15 * n), a, visual=False, phys="wood_thin", name="st_pallets")
    del d


def tiles(c, lx, ly, yaw, unit_l, unit_w):
    """Centres of props of footprint unit_l (along the box's long side) x unit_w filling an oriented box."""
    a = math.radians(yaw)
    d = np.array([math.cos(a), math.sin(a)])
    n = np.array([-d[1], d[0]])
    long_x = lx >= ly
    L, W = (lx, ly) if long_x else (ly, lx)
    ax = d if long_x else n
    bx = n if long_x else d
    nl = max(1, int(L / unit_l + 0.3))
    nw = max(1, int(W / unit_w + 0.3))
    out = []
    for i in range(nl):
        for j in range(nw):
            p = np.asarray(c) + ax * ((i - (nl - 1) / 2) * L / nl) + bx * ((j - (nw - 1) / 2) * W / nw)
            out.append((p, math.degrees(math.atan2(ax[1], ax[0]))))
    return out


def condenser_stack(x, y, yaw, rng):
    """Two air-conditioning condensers stacked on a steel frame (kit): grey cabinets, a fan grille on the front,
    louvred sides; collision one box (sheet metal)."""
    a = math.radians(yaw)
    d = np.array([math.cos(a), math.sin(a)])
    n = np.array([-d[1], d[0]])
    for z0 in (Y + 0.1, Y + 1.15):
        g.emit_box("PGalv", (x, y, z0), (1.9, 0.9, 1.0), a, collide=False)
        for s in (-0.45, 0.45):
            c = np.array([x, y]) + d * s - n * 0.455
            pts = []
            for k in range(12):
                th = 2 * math.pi * k / 12
                q = c + d * (0.36 * math.cos(th))
                pts.append((q[0], q[1], z0 + 0.5 + 0.36 * math.sin(th)))
            ring = np.array(pts)
            ctr = np.array([c[0], c[1], z0 + 0.5])
            P = np.vstack([ctr, ring])
            faces = [(0, 1 + k, 1 + (k + 1) % 12) for k in range(12)]
            nrm = np.array([*(-n), 0.0])
            if np.dot(np.cross(P[faces[0][1]] - P[0], P[faces[0][2]] - P[0]), nrm) < 0:
                faces = [(f[0], f[2], f[1]) for f in faces]
            g.B.add("PWinFrame", P, faces, np.zeros((13, 2)), normals=np.tile(nrm, (13, 1)))
    for s in (-0.9, 0.9):
        for t in (-0.4, 0.4):
            c = np.array([x, y]) + d * s + n * t
            box("PSteel", c[0] - 0.03, c[1] - 0.03, Y, c[0] + 0.03, c[1] + 0.03, Y + 2.2, collide=False)
    g.emit_box("PGalv", (x, y, Y), (2.0, 1.0, 2.2), a, visual=False, phys="sheet_metal", name="st_condensers")
    del rng


VEHICLES = dict(panel_van=("panel_van", "panel_van_sage", "panel_van_clay", "panel_van_cream"),
                SUV=("suv_car", "suv_car_slate", "suv_car_red", "suv_car_cream", "suv_car_clay"),
                sedan=("sedan_car", "sedan_car_slate", "sedan_car_sage", "sedan_car_graphite"),
                pickup=("pickup_truck", "pickup_truck_sage", "pickup_truck_slate", "pickup_truck_cream"))


def cover_piece(c, rng):
    """One cover piece of the plan (cover station) as catalog props; returns the main prop."""
    x, y = c["at"]
    lx, ly = c["size"]
    yaw = c["yaw"]
    what = c["what"]
    long_yaw = yaw + (90.0 if ly > lx else 0.0)              # the box's long axis as a prop's local x
    flip = 180.0 if rng.random() < 0.5 else 0.0
    w = what.lower()
    if any(k in w for k in ("kiosk", "external stair", "sofa, mattress", "rammed", "backed up to the dock")):
        return None                       # kit-built, the move-out spill (theme_spills), placed by breaches / the bay
    if "camper" in w:                     # the layout's camper (RV bay 1, the SE corner): the catalog camper van
        return centred("camper_van", x, y, Y, long_yaw - 90.0 + flip)
    if "moving truck" in w or "box truck" in w:
        return centred("moving_truck", x, y, Y, long_yaw - 90.0 + flip)
    for key, ids in VEHICLES.items():
        if key.lower().replace("_", " ") in w or (key == "panel_van" and " van" in f" {w}"):
            pid = "suv_car_open" if (key == "SUV" and "boot open" in w) else ids[int(rng.integers(0, len(ids)))]
            return centred(pid, x, y, Y, long_yaw - 90.0 + flip)
    if "car that died" in w:
        return centred("sedan_car_slate", x, y, Y, long_yaw - 90.0 + 180.0)
    if "roll-off skip" in w:
        pid = "rolloff_skip_wood" if "furniture" in w else ["rolloff_skip", "rolloff_skip_rubble", "rolloff_skip_green",
                                                             "rolloff_skip_metal"][int(rng.integers(0, 4))]
        return centred(pid, x, y, Y, long_yaw + flip)
    if "dumpster" in w:
        out = None
        for p, a in tiles((x, y), lx, ly, yaw, 1.6, 1.2):
            out = prop("dumpster", p[0], p[1], Y, yaw=a + flip)
        return out
    if "concrete pipe" in w:
        for p, a in tiles((x, y), lx, ly, yaw, 1.6, 2.0):
            prop("concrete_pipe", p[0], p[1], Y, yaw=a + 90.0)
        return None
    if "ibc" in w:
        for p, a in tiles((x, y), lx, ly, yaw, 1.25, 1.2):
            prop("drum_cluster" if "drums" in w and rng.random() < 0.4 else "ibc_tank", p[0], p[1], Y, yaw=a)
            if "two high" in w:
                prop("ibc_tank", p[0], p[1], Y + 1.17, yaw=a + rng.normal(0, 4))
        return None
    if "condenser" in w:
        for p, a in tiles((x, y), lx, ly, yaw, 2.0, 1.0):
            condenser_stack(p[0], p[1], a, rng)
        return None
    if "generator" in w:
        return centred("generator_standby", x, y, Y, long_yaw)
    if "fuel tank" in w:
        return centred("fuel_tank_bunded", x, y, Y, long_yaw)
    if "gas-bottle cage" in w:
        return centred("hazmat_cage", x, y, Y, long_yaw - 90.0)
    if "garage shelving" in w:
        return centred("garage_shelving", x, y, Y, long_yaw)
    if "workbench" in w:
        return centred("workbench", x, y, Y, long_yaw)
    if "cable drum" in w:
        return centred("cable_drum", x, y, Y, long_yaw)
    if "insulation" in w:
        for p, a in tiles((x, y), lx, ly, yaw, 1.45, 1.75):
            prop("pallet_empty", p[0], p[1], Y, yaw=a)
            prop("insulation_rolls", p[0], p[1], Y + 0.17, yaw=a)
        return None
    if "tarped" in w:
        for p, a in tiles((x, y), lx, ly, yaw, 1.9, 1.24):
            prop("tarped_stack", p[0], p[1], Y, yaw=a)
            prop("tarped_stack", p[0], p[1], Y + 0.93, yaw=a + rng.normal(0, 5))
        return None
    if "block pallets" in w:
        for p, a in tiles((x, y), lx, ly, yaw, 1.67, 1.05):
            prop("block_pallet", p[0], p[1], Y, yaw=a)
            prop("block_pallet", p[0], p[1], Y + 1.23, yaw=a + rng.normal(0, 3))
        return None
    if "water barrier" in w:
        for p, a in tiles((x, y), lx, ly, yaw, 2.0, 0.76):
            prop("water_barrier", p[0], p[1], Y, yaw=a + rng.normal(0, 6))
        return None
    if "fly-tip" in w or "hoarder's spill" in w:
        return centred("flytip_pile", x, y, Y, long_yaw + rng.uniform(-20, 20))
    if "contractor's spill" in w:
        centred("timber_stack", x, y + 0.3, Y, long_yaw)
        prop("cable_drum", x - 0.2, y - 0.9, Y, yaw=long_yaw + 70.0)
        return None
    if "scrap heap" in w:                 # tyres and crates stacked high (the catalog scrap heap collides 0.75 high)
        for k, (p, a) in enumerate(tiles((x, y), lx, ly, yaw, 1.02, 1.02)):
            if k == 0:
                prop("tyre_stack", p[0], p[1], Y, yaw=a + 90.0)
                continue
            prop("box_stack" if k % 2 else "wood_crate", p[0], p[1], Y, yaw=a + rng.normal(0, 6))
            prop("box_stack", p[0], p[1], Y + 1.0, yaw=a + rng.normal(0, 8))
        return None
    if "box" in w or "moving kits" in w or "wardrobes" in w:
        n_hi = 2 if c["h"] > 1.5 else 1
        for p, a in tiles((x, y), lx, ly, yaw, 1.02, 1.02):
            for k in range(n_hi):
                prop("box_stack", p[0] + rng.normal(0, 0.04), p[1] + rng.normal(0, 0.04), Y + k * 1.0,
                     yaw=a + rng.normal(0, 6))
        if "wardrobes" in w:
            prop("wardrobe", x, y + 0.9, Y, yaw=long_yaw + 90.0, tilt=(0.0, -8.0))
        return None
    if "pallet" in w:
        for p, a in tiles((x, y), lx, ly, yaw, 1.2, 0.8):
            pallet_stack(p[0], p[1], a, c["h"], rng)
        return None
    print("storage: cover piece without a prop:", c["id"], what)
    return None


def theme_spills(rng):
    """What spilled out of the open units into the aisles: the half-done move-out (sofa, mattress, boxes, a
    standing lamp), the contractor's timber, the hoarder's bags."""
    st, F, s = ROW_FOUND["R2E04"]
    uput(F, s - 0.6, -1.3, "sofa", Y, face="left", spin=8)
    uput(F, s + 0.9, -0.9, "mattress", Y, face="left", spin=-20, tilt=(0.0, 0.0))
    for k, (ds, dt) in enumerate(((0.2, -2.6), (-1.2, -2.4), (1.2, -2.2))):
        uput(F, s + ds, dt, ["box_large", "box_medium_open", "suitcase"][k], Y, spin=rng.uniform(0, 360))
    uput(F, s + 1.4, -1.9, "floor_lamp", Y, spin=0.0, tilt=(0.0, 70.0))
    uput(F, s - 1.6, -0.7, "cage_trolley", Y, spin=12.0)                    # the move-out's cage trolley
    prop("cage_trolley", 1150.3, 775.6, Y, yaw=20.0)                         # by the moving kits for sale
    prop("pallet_truck", 1093.7, 777.4, Y, yaw=8.0)                          # by the yard's pallet stack
    st, F, s = ROW_FOUND["R5W03"]
    uput(F, s + 0.4, -0.8, "bin_bag_heap", Y, spin=30)


def behind(rec, dist):
    """The point `dist` metres behind a vehicle prop (along its local +y, away from its front)."""
    a = math.radians(rec["yaw_deg"])
    x, y = rec["position"][:2]
    return x - math.sin(a) * dist, y + math.cos(a) * dist


# The aisle stations as built: each blocks the aisle at chest height except a 2.6 m walking gap on alternate sides,
# with the plan's story pieces first (from the side away from the gap), then fillers. Station y's keep clear of the
# open, ajar and looted units' doors. (aisle, y, gap side, pieces)
AISLE_X = dict(W=(X0 + 0.3, 1089.0 - 0.65), A1=(1097.65, 1108.35), A2=(1117.65, 1128.35), A3=(1137.65, 1148.35),
               A4=(1157.65, 1168.35), A5=(1177.65, 1187.05), E=(BX1 + 0.15, X1 - 0.3))
# Stations block at chest height with full-height pieces (vans, skips, the truck, cages, pallets, boxes and IBCs two
# high, dumpsters, pipes, shelving, condensers); the cars (their bonnets and beds are below chest height) park
# between the stations (CARS).
STATIONS = [
    ("W", 790.0, "e", ["pipes", "pallets", "boxes2"]),
    ("W", 812.0, "w", ["van", "pallets"]),
    ("W", 836.5, "e", ["boxes2", "pallets", "ibc2"]),
    ("W", 866.0, "w", ["pallets", "boxes2", "workbench", "pallets"]),
    ("A1", 791.0, "w", ["pallets", "boxes2", "pallets"]),
    ("A1", 806.0, "e", ["ibc2", "boxes2", "pallets"]),
    ("A1", 822.0, "w", ["van", "pallets"]),
    ("A1", 845.0, "e", ["dumpster", "pallets", "boxes2"]),
    ("A1", 872.0, "w", ["pipes", "insulation", "pallets"]),
    ("A2", 789.5, "e", ["pipes", "pallets"]),
    ("A2", 821.0, "w", ["van", "boxes2"]),
    ("A2", 840.0, "e", ["pallets", "boxes2", "pallets"]),
    ("A2", 866.0, "w", ["dumpster_loot", "boxes2", "pipes"]),
    ("A3", 792.5, "e", ["pallets", "boxes2", "pallets"]),
    ("A3", 806.0, "w", ["pallets", "boxes2", "pallets"]),
    ("A3", 836.0, "truck", ["truck"]),
    ("A3", 868.0, "w", ["skip", "boxes2"]),
    ("A4", 791.0, "w", ["pipes", "pallets"]),
    ("A4", 809.5, "e", ["skip", "boxes2"]),
    ("A4", 840.0, "w", ["ibc2", "pallets", "boxes2"]),
    ("A4", 866.0, "e", ["van", "pipes"]),
    ("A5", 790.0, "e", ["pipes", "pallets", "boxes2"]),
    ("A5", 814.0, "w", ["cage", "van"]),
    ("A5", 838.0, "e", ["ibc2", "pallets", "ibc2"]),
    ("A5", 864.0, "w", ["skip", "pallets"]),
    ("E", 798.0, "e", ["generator"]),
    ("E", 820.0, "w", ["condensers", "pallets", "boxes2"]),
    ("E", 840.0, "e", ["skip_along", "pallets", "pallets"]),
    ("E", 857.0, "w", ["condensers", "ibc2", "pallets"]),
    ("E", 878.0, "e", ["skip"]),
]
# under the walkway (between its posts) at the A5 stations whose gap is on the west: pallets against the block
UNDER_WALKWAY = [814.0]
# Cars between the stations, parked along a row face (long axis along y): (aisle, y, side, kind)
CARS = [("A1", 834.0, "e", "suv"), ("A1", 862.0, "w", "pickup"), ("A2", 853.0, "w", "suv_open"),
        ("A3", 820.0, "w", "sedan"), ("A4", 826.0, "e", "sedan"), ("A5", 851.0, "w", "suv"),
        ("W", 826.0, "w", "sedan")]
# chest-height width along the aisle's cross axis (x) of each piece
PIECE_W = dict(pipes=4.05, pallets=1.26, boxes2=1.04, ibc2=1.24, van=4.5, suv=4.45, suv_open=4.45, sedan=4.6,
               pickup=5.3, skip=6.2, skip_along=2.6, dumpster=1.58, dumpster_loot=1.58, cage=3.25, shelving=3.7,
               workbench=2.45, insulation=1.22, condensers=2.05, generator=6.6)


def place_piece(kind, x, y, rng):
    """One station piece centred at (x, y), its chest-height length along x."""
    flip = 180.0 if rng.random() < 0.5 else 0.0
    jy = float(np.clip(rng.normal(0, 0.45), -0.8, 0.8))   # the pieces of a station stand out of line
    if kind in ("van", "suv", "suv_open", "sedan", "pickup"):
        ids = dict(van=VEHICLES["panel_van"], suv=VEHICLES["SUV"], suv_open=("suv_car_open",),
                   sedan=VEHICLES["sedan"], pickup=VEHICLES["pickup"])[kind]
        return centred(ids[int(rng.integers(0, len(ids)))], x, y + jy, Y, -90.0 + flip + rng.normal(0, 4))
    if kind in ("skip", "skip_along"):
        pid = ["rolloff_skip", "rolloff_skip_rubble", "rolloff_skip_green", "rolloff_skip_metal"][int(rng.integers(0, 4))]
        return centred(pid, x, y + jy, Y, (90.0 if kind == "skip_along" else 0.0) + flip + rng.normal(0, 2))
    if kind == "pipes":
        for dx in (-1.0, 1.0):
            prop("concrete_pipe", x + dx, y + jy, Y, yaw=rng.normal(0, 3))
        return None
    if kind == "pallets":
        yaw = rng.normal(0, 9)
        h = float(rng.choice([1.5, 1.65, 1.8, 1.95]))
        pallet_stack(x, y + jy, yaw, h, rng)
        if rng.random() < 0.3:                          # a carton left on top (the stack's top: 0.15 m a pallet)
            prop(rng.choice(["box_medium", "box_large", "box_medium_open"]), x + rng.normal(0, 0.2), y + jy,
                 Y + 0.15 * round(h / 0.15), yaw=rng.uniform(0, 360))
        return None
    if kind == "boxes2":
        for k in range(2):
            prop("box_stack" if k or rng.random() < 0.9 else "wood_crate", x + rng.normal(0, 0.03),
                 y + jy + rng.normal(0, 0.03), Y + k * 1.0, yaw=rng.normal(0, 12))
        if rng.random() < 0.35:
            prop("box_stack", x + rng.normal(0, 0.05), y + jy, Y + 2.0, yaw=rng.normal(0, 15))
        return None
    if kind == "ibc2":
        prop("ibc_tank", x, y + jy, Y, yaw=rng.normal(0, 4))
        prop("ibc_tank", x, y + jy, Y + 1.17, yaw=rng.normal(0, 6))
        return None
    if kind in ("dumpster", "dumpster_loot"):
        return prop("dumpster", x, y + jy, Y, yaw=flip + rng.normal(0, 5))
    if kind == "cage":
        return centred("hazmat_cage", x, y + jy, Y, -90.0 + flip)
    if kind == "shelving":
        return centred("garage_shelving", x, y + jy, Y, flip)
    if kind == "workbench":
        return centred("workbench", x, y + jy, Y, flip)
    if kind == "insulation":
        pallet_stack(x, y + jy, 0.0, 0.15, rng)
        return prop("insulation_rolls", x, y + jy, Y + 0.15, yaw=rng.normal(0, 6))
    if kind == "condensers":
        condenser_stack(x, y + jy, 0.0, rng)
        return None
    if kind == "generator":
        centred("generator_standby", x, y - 0.6, Y, flip)
        return centred("fuel_tank_bunded", x - 1.5, y + 2.2, Y, 0.0)
    raise ValueError(kind)


STATION_LOG = []                                         # (aisle, y, piece, x0, x1) as built, for the report


def station(aisle, y, gap, kinds, rng, placed):
    lo, hi = AISLE_X[aisle]
    if gap == "truck":                  # the moving truck parked across the main aisle at 40 degrees, a gap at its cab
        rec = centred("moving_truck", lo + 4.4, y, Y, -50.0)
        placed.append(("truck", rec))
        return
    G = 2.6
    if aisle == "W" and abs(y - 834.0) < 4.0:
        lo = X0 + 3.0                                   # the SUV rammed through the breach holds the lane's west side
    a, b = (lo + G, hi - 0.15) if gap == "w" else (lo + 0.15, hi - G)
    cur = b if gap == "w" else a                        # fill from the side away from the gap
    sgn = -1 if gap == "w" else 1
    seq = list(kinds)
    fill = ["pallets", "boxes2", "ibc2", "pallets", "insulation", "boxes2"]
    k = int(rng.integers(0, len(fill)))
    while True:
        kind = seq.pop(0) if seq else fill[k % len(fill)]
        k += 1
        w = PIECE_W[kind]
        end = cur + sgn * w
        if (sgn > 0 and end > b + 0.05) or (sgn < 0 and end < a - 0.05):
            if kind in fill or not seq:
                if PIECE_W["boxes2"] <= abs((b if sgn > 0 else a) - cur) + 0.05 and kind != "boxes2":
                    seq = ["boxes2"]
                    continue
                break
            continue
        rec = place_piece(kind, (cur + end) / 2, y, rng)
        placed.append((kind, rec))
        STATION_LOG.append((aisle, y, kind, round(min(cur, end), 2), round(max(cur, end), 2)))
        cur = end + sgn * 0.08


def cover(rng):
    placed = {}
    for c in PLAN["cover"]:
        if c["id"][0] in ("S", "N"):                    # the apron and the north lane: the plan's pieces
            placed[c["id"]] = (cover_piece(c, rng), c)
    stations = []
    STATION_LOG.clear()
    for aisle, y, gap, kinds in STATIONS:
        station(aisle, y, gap, kinds, rng, stations)
    for y in UNDER_WALKWAY:
        pallet_stack(1188.15, y, 90.0, 1.8, rng)
        prop("box_stack", 1188.3, y + 1.3, Y, yaw=rng.normal(0, 6))
        prop("box_stack", 1188.3, y + 1.3, Y + 1.0, yaw=rng.normal(0, 8))
    for aisle, y, side, kind in CARS:                    # cars along a row face, between the stations
        lo, hi = AISLE_X[aisle]
        x = lo + 1.6 if side == "w" else hi - 1.6
        ids = dict(suv=VEHICLES["SUV"], suv_open=("suv_car_open",), sedan=VEHICLES["sedan"],
                   pickup=VEHICLES["pickup"])[kind]
        rec = centred(ids[int(rng.integers(0, len(ids)))], x, y, Y, (180.0 if rng.random() < 0.5 else 0.0)
                      + rng.normal(0, 6))
        stations.append((kind, rec))
    with open(os.path.join(HERE, "..", "_work", "storage_stations.json"), "w", encoding="utf-8") as f:
        json.dump(STATION_LOG, f, indent=0)
    theme_spills(rng)
    # the loot that rides with the cover: a backpack by the A1 van, a toolbox by the pickup's tailgate in bay 2,
    # two dumpsters (A2's station and the skip yard)
    van = next(r for k, r in stations if k == "van" and 1097 < r["position"][0] < 1109 and abs(r["position"][1] - 822) < 4)
    c = prop("backpack", van["position"][0] - 2.9, 822.0 + 2.0, Y, yaw=rng.uniform(0, 360), lootable=True,
             cid="storage_backpack_a1van")
    spot("storage_loot_a1_van", c, "L1", note="dropped by the A1 panel van")
    pick = next(r for r, c in placed.values() if r and c["what"] == "pickup in bay 2")
    bx, by = behind(pick, 3.2)
    c = prop("toolbox", bx + 0.6, by, Y, yaw=15.0, lootable=True, cid="storage_toolbox_vc")
    spot("storage_loot_vc_pickup", c, "L1", note="by the pickup's tailgate in bay 2")
    d = next(r for k, r in stations if k == "dumpster_loot")
    d["lootable"], d["id"] = True, "storage_dumpster_a2"
    spot("storage_loot_dumpster_a2", d, "L1", note="a dumpster in A2")
    d = next((p for p in PROPS if p["prop_id"] == "dumpster" and abs(p["position"][0] - 1199.0) < 1.0
              and abs(p["position"][1] - 882.8) < 1.5), None)
    d["lootable"], d["id"] = True, "storage_dumpster_skipyard"
    spot("storage_loot_dumpster_skipyard", d, "L1", note="the skip yard's dumpster")


# ------------------------------------------------------------------ loot and props
def loot():
    """Loot spots (placements.ron loot_spots) and the catalog containers placed with them (instances)."""
    return list(SPOTS), [p for p in PROPS if p.get("lootable")]


def dressing():
    """The catalog dressing placed by build() (placements.ron instances), the containers left out."""
    return [p for p in PROPS if not p.get("lootable")]


# ------------------------------------------------------------------ entry point
def build(module):
    global g, Y
    g = module
    K.g = module
    PROPS.clear()
    SPOTS.clear()
    BLOCK_FOUND.clear()
    ROW_FOUND.clear()
    LOCKED_DOORS.clear()
    Y = float(g.T.z(1145.0, 826.0))

    def tris():
        parts = list(g.B.b.values()) + list(g.B.groups.values())
        return sum(sum(len(f) for f in e["f"]) for e in parts)
    t0, c0 = tris(), len(g.C.vols)
    for k, r in enumerate(RW["rows"]):
        row(r["id"], r["x0"], r["breezeway"], np.random.default_rng(1100 + k))
    block(np.random.default_rng(1201))
    loading_bay(np.random.default_rng(1202))
    office(np.random.default_rng(1203))
    vehicle_canopy(np.random.default_rng(1204))
    gate(np.random.default_rng(1205))
    fence(np.random.default_rng(1206))
    ground(np.random.default_rng(1207))
    site_lights(np.random.default_rng(1208))
    furnish(np.random.default_rng(1209))
    cover(np.random.default_rng(1210))
    g.REPORT["storage"] = dict(yard_z=round(Y, 3), props=len(PROPS), spots=len(SPOTS), kit_triangles=tris() - t0,
                               collision_volumes=len(g.C.vols) - c0,
                               locked_doors={u: d["node"] for u, d in sorted(LOCKED_DOORS.items())})
