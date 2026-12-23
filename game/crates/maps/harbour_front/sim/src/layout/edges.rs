//! Where the port's ground ends, and what stands between its yards. Opaque wind screens block sight along the sector fences.
//! Only the
//! outer edge has a clip over it, and each stretch of it is something a port would end at: a scanner tunnel over the
//! road, a retaining wall under the hill, a row of boxes, the back of a shed, the quay.
use super::*;

const WALL_H: f32 = 3.2;
pub const PALISADE_H: f32 = 2.4;
/// The road through the scanner tunnels at the street's ends (y), their depth and height.
const ROAD: (f32, f32) = (-10.8, -1.2);
const TUNNEL_D: f32 = 5.0;
pub const TUNNEL_Z: (f32, f32) = (5.6, 7.4);

pub(super) fn build(k: &mut Kit) {
    street_ends(k);
    west(k);
    south(k);
    east(k);
    water(k);
    inside(k);
    k.clip(BOUNDS.grow(1.0), CEILING, CEILING + 1.0);
}

/// A straight wall with nothing over it but the clip, to the ceiling.
fn edge(k: &mut Kit, skin: Skin, r: Rect, h: f32) {
    k.solid(FrontRole::Wall(skin), r, 0.0, h, skin.look());
    k.clip(r, h, CEILING);
}

/// A row of boxes as an edge: each `(x0, y0)` its south-west corner, its height in boxes.
fn boxes(k: &mut Kit, along_x: bool, at: &[(f32, f32, u8)]) {
    let (l, w, h) = (super::super::port::BOX_L, super::super::port::BOX_W, super::super::port::BOX_H);
    for (i, &(x, y, n)) in at.iter().enumerate() {
        let r = if along_x { Rect::new(x, y, x + l, y + w) } else { Rect::new(x, y, x + w, y + l) };
        let look = [L::ContainerBlue, L::ContainerOrange, L::ContainerTeal, L::ContainerRed][(i + at.len()) % 4];
        k.solid(FrontRole::Stack { along_x }, r, 0.0, h * n as f32, look);
    }
}

/// The street runs into a customs scanner at each end: strip curtains over both lanes. Trucks drive through them.
fn street_ends(k: &mut Kit) {
    for (x0, x1, inner) in
        [(STREET.x0 - TUNNEL_D, STREET.x0, STREET.x0 - 0.5), (STREET.x1, STREET.x1 + TUNNEL_D, STREET.x1 + 0.5)]
    {
        for (y0, y1) in [(STREET.y0, ROAD.0), (ROAD.1, STREET.y1)] {
            k.solid(FrontRole::Tunnel, Rect::new(x0, y0, x1, y1), 0.0, TUNNEL_Z.0, L::Wall);
        }
        k.solid(FrontRole::Tunnel, Rect::new(x0, STREET.y0, x1, STREET.y1), TUNNEL_Z.0, TUNNEL_Z.1, L::Wall);
        k.clip(Rect::new(x0, STREET.y0, x1, STREET.y1), TUNNEL_Z.1, CEILING);
        let c = Rect::new(inner - 0.1, ROAD.0, inner + 0.1, ROAD.1);
        k.b.add(c, 0.0, TUNNEL_Z.0, BrushKind::BulletOnly, L::Invisible);
        k.clip(c, 0.0, TUNNEL_Z.0);
        k.show(FrontRole::Curtain, c, 0.0, TUNNEL_Z.0);
    }
}

fn west(k: &mut Kit) {
    // the weighbridge's wall south of the road, the bonded road's north of it
    edge(k, Skin::Precast, Rect::new(STREET.x0, STREET.y0 - 0.4, YARD.x0, STREET.y0), WALL_H);
    edge(k, Skin::Precast, Rect::new(STREET.x0, STREET.y1, YARD.x0 - 0.4, STREET.y1 + 0.4), WALL_H);
    // the depots' strip
    edge(k, Skin::Precast, Rect::new(YARD.x0 - 0.4, SOUTH_EDGE, YARD.x0, STREET.y0 - 0.4), WALL_H);
    // the yard's west side: sheet piling, two rows of boxes from the yard next door, the quay's old wall
    edge(k, Skin::Sheet, Rect::new(YARD.x0 - 0.4, STREET.y1, YARD.x0, 20.0), WALL_H);
    boxes(k, false, &[(-2.94, 20.1, 2), (-2.94, 32.4, 3)]);
    k.clip(Rect::new(-0.5, 20.0, 0.0, 44.7), 0.0, CEILING);
    edge(k, Skin::Precast, Rect::new(YARD.x0 - 0.4, 44.7, YARD.x0, QUAY_EDGE + 0.6), WALL_H);
}

/// The hill comes down to the port behind a retaining wall, broken by the Town Steps.
fn south(k: &mut Kit) {
    let (y, t) = (SOUTH_EDGE, town::SITE);
    for (a, b) in [(YARD.x0 - 0.4, t.x0), (t.x1, STREET.x1 + 0.4)] {
        edge(k, Skin::Retaining, Rect::new(a, y - 0.6, b, y), WALL_H);
    }
    // in front of the town's terraces it is their parapet: the map goes on behind it
    for (a, b) in [(t.x0, town::STEPS.0), (town::STEPS.1, t.x1)] {
        k.solid(FrontRole::Wall(Skin::Retaining), Rect::new(a, y - 0.6, b, y), 0.0, WALL_H, L::Concrete);
    }
}

fn east(k: &mut Kit) {
    // the staff district's side: the back of the ropeworks
    edge(k, Skin::Sheet, Rect::new(STREET.x1, SOUTH_EDGE, STREET.x1 + 0.4, STREET.y0), 4.4);
    // north of the street, up to the Backreach
    edge(k, Skin::Precast, Rect::new(STREET.x1, STREET.y1, STREET.x1 + 0.4, BACKREACH.y0), WALL_H);
    // the Backreach: the terminal's boxes on two sides
    let y = BACKREACH.y0 - 2.6;
    boxes(k, true, &[(165.6, y, 2), (178.0, y, 3), (190.4, y, 2), (202.8, y, 3), (215.2, y, 3)]);
    k.clip(Rect::new(STREET.x1, BACKREACH.y0 - 0.1, BACKREACH.x1 + 0.1, BACKREACH.y0), 0.0, CEILING);
    let x = BACKREACH.x1 + 0.1;
    boxes(k, false, &[(x, 8.0, 3), (x, 20.4, 2)]);
    k.clip(Rect::new(BACKREACH.x1, BACKREACH.y0, BACKREACH.x1 + 0.1, BACK_LANE.y0), 0.0, CEILING);
    boxes(k, true, &[(232.7, BACK_LANE.y0 - 2.5, 3), (245.1, BACK_LANE.y0 - 2.5, 2)]);
    k.clip(Rect::new(BACKREACH.x1, BACK_LANE.y0 - 0.1, BACK_LANE.x1, BACK_LANE.y0), 0.0, CEILING);
    // Berth 0 and the end of its lane
    edge(k, Skin::Bunker, Rect::new(BACK_LANE.x1, BACK_LANE.y0 - 0.1, BACK_LANE.x1 + 0.4, BERTH0.y0), WALL_H);
    edge(k, Skin::Bunker, Rect::new(BACK_LANE.x1 + 0.4, BERTH0.y0 - 0.4, BERTH0.x1 + 0.4, BERTH0.y0), WALL_H);
}

/// The sea: the quay's edge stops a walk or a jump into the gap, and nobody flies out over the water.
fn water(k: &mut Kit) {
    let t = 1.0;
    let low = BOTTOM - 1.0;
    k.clip(Rect::new(YARD.x1 - t, QUAY_EDGE, YARD.x1, BOUNDS.y1), low, CEILING);
    k.clip(Rect::new(YARD.x1 - t, BOUNDS.y1 - t, BOUNDS.x1 + t, BOUNDS.y1), low, CEILING);
    // the ship's far side and abaft her stern there is only water: a jump over the rail there was a death by accident
    k.clip(Rect::new(YARD.x1, HULL.y1 + 0.3, BERTH0.x1, BOUNDS.y1 - t), low, CEILING);
    k.clip(Rect::new(YARD.x1, HULL.y0 + 5.0, HULL.x0 - 5.6, HULL.y1 + 0.3), low, CEILING);
    // Berth 0's quay ends in the sea on two sides
    k.clip(Rect::new(BERTH0.x1, BERTH0.y0, BERTH0.x1 + t, BOUNDS.y1), low, CEILING);
    k.rail(Rect::new(BERTH0.x1 - 0.2, BERTH0.y0, BERTH0.x1, QUAY_EDGE), 0.0, 1.1);
    // the yard's quay clip stops at its old ceiling: on up to the new one
    k.clip(Rect::new(YARD.x0, QUAY_EDGE, YARD.x1, QUAY_EDGE + 0.6), harbour_yard::dims::CEILING, CEILING);
    // the apron's low quay clip, open at the two gangways' feet
    let feet = [(GANGWAY_FOOT.x0, GANGWAY_FOOT.x1), (STORES_FOOT.x0, STORES_FOOT.x1)];
    for (a, b) in spans(YARD.x1, BERTH0.x1, &feet) {
        k.clip(Rect::new(a, QUAY_EDGE, b, QUAY_EDGE + 0.6), 0.0, QUAY_CLIP_H);
    }
}

/// What a stretch of fence inside the port is.
enum Run {
    Wall(Skin),
    Pales,
    Mesh,
}

/// The fences between the sectors: part wall, part palisade, with gates that stand open.
fn inside(k: &mut Kit) {
    use Run::*;
    // Harbour Yard's south fence on the street (its gates: x 8 to 14 and 91 to 97, the port gate between them)
    for (a, b, run) in [
        (0.0, 8.0, Wall(Skin::Precast)),
        (14.0, 30.0, Wall(Skin::Sheet)),
        (30.0, 45.0, Pales),
        (45.0, 60.0, Mesh),
        (60.0, 75.0, Pales),
        (75.0, 91.0, Wall(Skin::Sheet)),
        (97.0, 105.0, Wall(Skin::Precast)),
    ] {
        fence(k, run, Rect::new(a, -0.3, b, 0.0));
    }
    // its east fence on the block (gates: y 22 to 28 and 50 to 56)
    for (a, b, run) in [
        (0.0, 12.0, Wall(Skin::Precast)),
        (12.0, 22.0, Pales),
        (28.0, 39.0, Wall(Skin::Sheet)),
        (39.0, 50.0, Pales),
        (56.0, 62.0, Wall(Skin::Precast)),
    ] {
        fence(k, run, Rect::new(YARD.x1, a, YARD.x1 + 0.3, b));
    }
    for x in [14.0, 97.0] {
        gate(k, x);
    }
    // the block on the street
    fence(k, Pales, Rect::new(BLOCK_FENCE.0, -0.3, BLOCK_FENCE.1, 0.0));
    // the depots' strip and the staff district, with a way through
    for (a, b, run) in
        [(SOUTH_EDGE, -57.5, Wall(Skin::Precast)), (-50.5, -36.0, Wall(Skin::Sheet)), (-36.0, -24.0, Pales)]
    {
        fence(k, run, Rect::new(YARD.x1, a, YARD.x1 + 0.3, b));
    }
    // the staff district's car park on the street
    fence(k, Pales, Rect::new(147.0, STREET.y0 - 0.3, STREET.x1, STREET.y0));
    fence(k, Mesh, Rect::new(129.0, STREET.y0 - 0.3, 137.0, STREET.y0));
    // the apron and the Backreach, open at three lanes
    let y = BACKREACH.y1;
    for (a, b, run) in
        [(178.0, 190.0, Mesh), (204.8, 214.0, Pales), (214.0, 225.0, Wall(Skin::Sheet)), (236.0, 247.0, Mesh)]
    {
        fence(k, run, Rect::new(a, y - 0.3, b, y));
    }
    // the truck road and the Backreach
    for (a, b) in [(8.0, 13.0), (21.0, 28.0)] {
        fence(k, Mesh, Rect::new(STREET.x1, a, STREET.x1 + 0.3, b));
    }
    // Berth 0's own fence, with a gap the guards' vans used
    for (a, b) in [(BERTH0.y0, 46.0), (51.5, 62.0)] {
        fence(k, Wall(Skin::Bunker), Rect::new(BERTH0.x0, a, BERTH0.x0 + 0.3, b));
    }
}

fn fence(k: &mut Kit, run: Run, r: Rect) {
    match run {
        Run::Wall(skin) => k.solid(FrontRole::Wall(skin), r, 0.0, 2.8, skin.look()),
        Run::Pales | Run::Mesh => {
            k.solid(FrontRole::Pales { mesh: matches!(run, Run::Mesh) }, r, 0.0, PALISADE_H, L::Metal);
        }
    }
}

/// A sliding gate's leaf, run back along the inside of the fence from its opening's east post at `x`.
fn gate(k: &mut Kit, x: f32) {
    let r = Rect::new(x + 0.1, 0.1, x + 6.3, 0.3);
    k.solid(FrontRole::GateLeaf, r, 0.0, PALISADE_H, L::Metal);
}
