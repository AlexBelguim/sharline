//! Worn armor: the data, which plates each tier wears, where they attach, that they grow with the tier and clear
//! the body, every frame's real GLB, and the plates following gear changes in a running app.

use super::shape::{Arc, BONES, BodyFrame, Build, Geo, Paint, Piece, Plates, Side, Skeleton, pieces_for, zone_bones};
use super::*;
use bevy::math::{Mat4, Quat, Vec2, Vec3};
use std::collections::BTreeSet;

fn look() -> &'static ArmorLook {
    ArmorLook::embedded()
}

/// Rain's bind pose (the bones' places, measured from `rain.glb`), turned by `turn` and moved by `shift`: each bone
/// also gets a turn of its own, as a real rig's bones do.
fn rain_skeleton(turn: Quat, shift: Vec3) -> Skeleton {
    let left = [
        ("upperarm", Vec3::new(0.118, 1.309, -0.004)),
        ("lowerarm", Vec3::new(0.332, 1.299, -0.014)),
        ("hand", Vec3::new(0.553, 1.289, 0.013)),
        ("thigh", Vec3::new(0.085, 0.896, 0.023)),
        ("calf", Vec3::new(0.079, 0.490, 0.026)),
        ("foot", Vec3::new(0.069, 0.081, 0.004)),
    ];
    let mut at: Vec<(String, Vec3)> = vec![
        ("pelvis".into(), Vec3::new(0.0, 0.86, 0.02)),
        ("spine_03".into(), Vec3::new(0.0, 1.212, 0.031)),
        ("neck_01".into(), Vec3::new(0.0, 1.351, 0.015)),
        ("head".into(), Vec3::new(0.0, 1.457, 0.017)),
    ];
    for (limb, p) in left {
        at.push((format!("{limb}_l"), p));
        at.push((format!("{limb}_r"), Vec3::new(-p.x, p.y, p.z)));
    }
    let joints: Vec<(String, Mat4)> = at
        .into_iter()
        .enumerate()
        .map(|(i, (name, p))| {
            let own = Quat::from_euler(bevy::math::EulerRot::XYZ, 0.3 * i as f32, -0.2 * i as f32, 0.1 * i as f32);
            let global = Mat4::from_rotation_translation(turn * own, turn * p + shift);
            (name, global.inverse())
        })
        .collect();
    Skeleton::from_inverse_binds(joints.iter().map(|(n, m)| (n.as_str(), *m)))
}

fn plates(skel: &Skeleton, model: &str, zone: Zone, tier: u8) -> Plates {
    let l = look();
    let pieces = pieces_for(zone, tier, &l.unlock);
    Build { skel, frame: skel.frame().unwrap(), fit: l.fit(model).unwrap(), gap: l.gap }.plates(&pieces, l.tier(tier))
}

fn volume(p: &Plates) -> f32 {
    p.bounds().map_or(0.0, |(lo, hi)| (hi - lo).x * (hi - lo).y * (hi - lo).z)
}

#[test]
fn the_armor_data_is_sane() {
    let l = look();
    assert_eq!(l.tiers.len(), 4, "tiers I to IV");
    for w in l.tiers.windows(2) {
        assert!(w[1].size > w[0].size && w[1].thick > w[0].thick, "each tier covers more than the one below");
    }
    for p in Piece::ALL {
        let u = l.unlock.get(&p).copied();
        assert!(u.is_some_and(|u| (1..=4).contains(&u)), "{p:?} comes on at a tier I-IV ({u:?})");
    }
    for zone in Zone::ALL {
        assert!(!pieces_for(zone, 1, &l.unlock).is_empty(), "{zone:?}: tier I wears something");
    }
    assert!(l.accent_glow > 0.0 && l.gap > 0.0 && l.gap < 0.05);
    assert!(l.fits.contains_key(&l.default_fit), "the default fit is there");
    // Every body a frame wears has its own measure.
    for frame in &vetf_sim::GameData::embedded().frames.frames {
        assert!(l.fits.contains_key(&frame.model), "frame {} wears {}, which has no fit", frame.id, frame.model);
    }
    for (model, f) in &l.fits {
        let limbs = [f.l, f.r].into_iter().flat_map(|s| [s.upperarm, s.lowerarm, s.thigh, s.calf]);
        assert!(limbs.into_iter().all(|x| x.out > 0.0 && x.side > 0.0 && x.out < 0.3), "{model}: limbs measured");
        assert!(f.head.half_w > 0.05 && f.torso.half_w > 0.05 && f.head.top > 0.1, "{model}: head and chest measured");
    }
}

#[test]
fn each_tier_wears_more_plates_and_keeps_the_ones_below() {
    let l = look();
    for zone in Zone::ALL {
        assert!(pieces_for(zone, 0, &l.unlock).is_empty(), "no cores, no plates");
        for tier in 1..4 {
            let (lo, hi) = (pieces_for(zone, tier, &l.unlock), pieces_for(zone, tier + 1, &l.unlock));
            assert!(lo.iter().all(|p| hi.contains(p)), "{zone:?} T{} keeps T{tier}'s plates", tier + 1);
            assert!(hi.len() > lo.len(), "{zone:?} T{} adds a plate", tier + 1);
            assert!(hi.iter().all(|p| p.zone() == zone), "only {zone:?}'s plates");
        }
        let all: Vec<Piece> = Piece::ALL.into_iter().filter(|p| p.zone() == zone).collect();
        assert_eq!(pieces_for(zone, 4, &l.unlock), all, "{zone:?} T4 wears every plate");
        assert_eq!(pieces_for(zone, 9, &l.unlock), all, "above IV is IV");
    }
}

#[test]
fn the_body_frame_comes_from_the_bones_however_the_rig_is_turned() {
    let plain = rain_skeleton(Quat::IDENTITY, Vec3::ZERO).frame().unwrap();
    // Rain faces +Z in her GLB with her right toward -X (glTF from Blender's -Y front, -X right).
    assert!(plain.up.dot(Vec3::Y) > 0.99 && plain.front.dot(Vec3::Z) > 0.99 && plain.right.dot(Vec3::NEG_X) > 0.99);
    let turn = Quat::from_euler(bevy::math::EulerRot::YXZ, 1.1, 0.4, -0.7);
    let turned = rain_skeleton(turn, Vec3::new(3.0, -1.0, 2.0)).frame().unwrap();
    for (a, b) in [(turned.up, plain.up), (turned.right, plain.right), (turned.front, plain.front)] {
        assert!(a.dot(turn * b) > 0.999, "the frame turns with the rig");
    }
    let BodyFrame { right, up, front } = turned;
    assert!(right.dot(up).abs() < 1e-5 && up.dot(front).abs() < 1e-5 && front.dot(right).abs() < 1e-5, "square");
}

#[test]
fn plates_ride_their_parts_bones_on_both_sides() {
    let skel = rain_skeleton(Quat::IDENTITY, Vec3::ZERO);
    assert!(skel.complete());
    for zone in Zone::ALL {
        for tier in 1..=4 {
            let p = plates(&skel, "rain", zone, tier);
            let bones: BTreeSet<&str> = p.parts.keys().map(|(b, _)| *b).collect();
            assert!(bones.iter().all(|b| zone_bones(zone).contains(b)), "{zone:?} T{tier} rides {bones:?}");
            assert!(p.parts.keys().any(|(_, paint)| *paint == Paint::Accent), "{zone:?} T{tier} shows its tier strip");
            assert!(p.parts.values().all(|g| g.positions.len() == g.normals.len() && g.triangles() > 0));
            if matches!(zone, Zone::Arms | Zone::Legs) {
                for side in ["_l", "_r"] {
                    assert!(bones.iter().any(|b| b.ends_with(side)), "{zone:?} T{tier}: both sides ({side})");
                }
                // A pair is a mirror image: as much on the left as on the right.
                let tris = |s: &str| {
                    p.parts.iter().filter(|((b, _), _)| b.ends_with(s)).map(|(_, g)| g.triangles()).sum::<usize>()
                };
                assert_eq!(tris("_l"), tris("_r"), "{zone:?} T{tier}");
            }
        }
    }
    // Tier I: a crown, a chest plate, forearm guards and shin guards.
    let t1 = |z| plates(&skel, "rain", z, 1).parts.keys().map(|(b, _)| *b).collect::<BTreeSet<_>>();
    assert_eq!(t1(Zone::Arms), BTreeSet::from(["lowerarm_l", "lowerarm_r"]), "forearm guards only");
    assert_eq!(t1(Zone::Legs), BTreeSet::from(["calf_l", "calf_r"]), "shin guards only");
}

#[test]
fn higher_tiers_cover_more_on_every_frame() {
    let skel = rain_skeleton(Quat::IDENTITY, Vec3::ZERO);
    for model in look().fits.keys() {
        for zone in Zone::ALL {
            let sizes: Vec<(usize, f32)> =
                (1..=4).map(|t| plates(&skel, model, zone, t)).map(|p| (p.triangles(), volume(&p))).collect();
            for w in sizes.windows(2) {
                assert!(w[1].0 > w[0].0 && w[1].1 > w[0].1, "{model} {zone:?}: each tier is bigger ({sizes:?})");
            }
        }
    }
}

/// No limb plate sinks into the limb it guards: every vertex of a limb's plates is outside the limb's measured
/// section (round its bone, in the plate's own directions).
#[test]
fn limb_plates_clear_the_limb() {
    let skel = rain_skeleton(Quat::IDENTITY, Vec3::ZERO);
    let frame = skel.frame().unwrap();
    for (model, fit) in &look().fits {
        for zone in [Zone::Arms, Zone::Legs] {
            let p = plates(&skel, model, zone, 4);
            for ((bone, paint), geo) in &p.parts {
                if *paint != Paint::Shell {
                    continue;
                }
                let side = if bone.ends_with("_l") { Side::L } else { Side::R };
                let sf = if side == Side::L { fit.l } else { fit.r };
                let (limb, child, face, lf) = match bone.trim_end_matches("_l").trim_end_matches("_r") {
                    "upperarm" => ("upperarm", "lowerarm", frame.up, sf.upperarm),
                    "lowerarm" => ("lowerarm", "hand", frame.up, sf.lowerarm),
                    "thigh" => ("thigh", "calf", frame.front, sf.thigh),
                    _ => ("calf", "foot", frame.front, sf.calf),
                };
                let o = skel.at(side.bone(limb)).unwrap();
                let axis = (skel.at(side.bone(child)).unwrap() - o).normalize();
                let a = Arc::round(o, axis, face, Vec2::ONE, (0.0, 1.0), 1.0, 0.0);
                // The section's widest radius: a plate need only clear the limb's outline, an ellipse.
                for v in &geo.positions {
                    let d = *v - o;
                    let (x, y) = (d.dot(a.p) / lf.out, d.dot(a.q) / lf.side);
                    assert!(x * x + y * y > 1.0, "{model} {bone}: a plate vertex inside the limb ({x:.2}, {y:.2})");
                }
            }
        }
    }
}

#[test]
fn a_baked_plate_sits_where_the_skin_puts_its_bind_pose() {
    // A turned, moved rig: the plate baked into a bone's space and carried by that bone's bind pose lands on the
    // plate as built, so under any pose it moves exactly as the skin round that bone.
    let skel = rain_skeleton(Quat::from_rotation_y(0.8), Vec3::new(1.0, 0.0, -2.0));
    let p = plates(&skel, "r6", Zone::Arms, 3);
    for ((bone, _), geo) in &p.parts {
        let baked = geo.moved(skel.to_bone(bone).unwrap());
        let back = baked.moved(skel.bind[bone]);
        for (a, b) in geo.positions.iter().zip(&back.positions) {
            assert!(a.distance(*b) < 1e-4);
        }
        for (a, b) in geo.normals.iter().zip(&back.normals) {
            assert!(a.dot(*b) > 0.9999);
        }
    }
    let baked = bake(look(), "r6", &skel, Zone::Arms, 3, Rig::Body).unwrap();
    assert_eq!(baked.len(), p.parts.len(), "every bone and paint baked");
}

#[test]
fn first_person_arms_wear_only_their_forearm_plates() {
    let skel = rain_skeleton(Quat::IDENTITY, Vec3::ZERO);
    for tier in 1..=4 {
        let fp = bake(look(), "rain", &skel, Zone::Arms, tier, Rig::FirstPerson).unwrap();
        assert!(!fp.is_empty(), "T{tier}");
        assert!(fp.iter().all(|(b, ..)| b.starts_with("lowerarm")), "T{tier}: no pauldron in the view");
    }
    assert!(Piece::ALL.iter().filter(|p| p.in_first_person()).all(|p| p.zone() == Zone::Arms));
}

#[test]
fn every_face_points_out_of_its_plate() {
    // A closed plate's faces all point away from it: the sum of each face's area times its normal is zero, and every
    // face of the crown points away from its middle.
    let skel = rain_skeleton(Quat::IDENTITY, Vec3::ZERO);
    for zone in Zone::ALL {
        let p = plates(&skel, "c3", zone, 4);
        for ((bone, paint), g) in &p.parts {
            let mut sum = Vec3::ZERO;
            for tri in g.indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|k| g.positions[tri[k] as usize]);
                let n = (b - a).cross(c - a);
                assert!(n.dot(g.normals[tri[0] as usize]) >= 0.0, "{bone} {paint:?}: a face wound against its normal");
                sum += n;
            }
            assert!(sum.length() < 1e-3, "{zone:?} {bone} {paint:?}: closed ({sum:?})");
        }
    }
}

// ---------------------------------------------------------------------------------------------- the real bodies

/// A GLB's skin: each joint's name and inverse bind matrix (None: the file is a Git LFS pointer, not checked out).
fn glb_joints(path: &std::path::Path) -> Option<Vec<(String, Mat4)>> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    if crate::render::rain::is_lfs_pointer(&bytes) {
        return None;
    }
    let u32_at = |o: usize| u32::from_le_bytes(bytes[o..o + 4].try_into().unwrap()) as usize;
    let json_len = u32_at(12);
    let j: serde_json::Value = serde_json::from_slice(&bytes[20..20 + json_len]).unwrap();
    let bin = 20 + json_len + 8;
    let skin = &j["skins"][0];
    let acc = &j["accessors"][skin["inverseBindMatrices"].as_u64().unwrap() as usize];
    let view = &j["bufferViews"][acc["bufferView"].as_u64().unwrap() as usize];
    let base =
        bin + view["byteOffset"].as_u64().unwrap_or(0) as usize + acc["byteOffset"].as_u64().unwrap_or(0) as usize;
    let joints = skin["joints"].as_array().unwrap();
    Some(
        joints
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let name = j["nodes"][n.as_u64().unwrap() as usize]["name"].as_str().unwrap_or("").to_string();
                let m: [f32; 16] = std::array::from_fn(|k| {
                    f32::from_le_bytes(bytes[base + i * 64 + k * 4..base + i * 64 + k * 4 + 4].try_into().unwrap())
                });
                (name, Mat4::from_cols_array(&m))
            })
            .collect(),
    )
}

#[test]
fn every_frame_body_and_its_arms_wear_every_tier() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/characters");
    let models: BTreeSet<String> =
        vetf_sim::GameData::embedded().frames.frames.iter().map(|f| f.model.clone()).collect();
    for model in &models {
        for (file, rig) in [(format!("{model}.glb"), Rig::Body), (format!("{model}_arms.glb"), Rig::FirstPerson)] {
            let Some(joints) = glb_joints(&root.join(model).join(&file)) else {
                eprintln!("{file} is not checked out (Git LFS): skipped");
                continue;
            };
            let skel = Skeleton::from_inverse_binds(joints.iter().map(|(n, m)| (rig_key(n), *m)));
            assert!(
                skel.complete(),
                "{file} has every bone ({:?})",
                BONES.iter().filter(|b| !skel.bind.contains_key(*b)).collect::<Vec<_>>()
            );
            let f = skel.frame().unwrap();
            assert!(f.up.dot(Vec3::Y) > 0.95 && f.front.dot(Vec3::Z) > 0.95, "{file}: upright, facing +Z ({f:?})");
            for zone in Zone::ALL {
                if rig == Rig::FirstPerson && zone != Zone::Arms {
                    continue;
                }
                for tier in 1..=4 {
                    let baked = bake(look(), model, &skel, zone, tier, rig).unwrap();
                    assert!(!baked.is_empty(), "{file} {zone:?} T{tier}");
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------- in an app

/// A body as `rain::spawn_rain` leaves it once its scene is in: bones by name under a body root, and a skinned mesh
/// whose joints are those bones.
fn spawn_body(app: &mut App, tiers: ZoneTable<u8>) -> (Entity, Entity, HashMap<&'static str, Entity>) {
    let skel = rain_skeleton(Quat::IDENTITY, Vec3::ZERO);
    let world = app.world_mut();
    let mut loadout =
        vetf_sim::player::Loadout::default_for(&vetf_sim::GameData::embedded(), vetf_sim::data::Mode::Range);
    loadout.halo.tiers = tiers;
    let player = world.spawn((PlayerVisual, PlayerLoadout(loadout))).id();
    let body = world.spawn((RainBody { model: "rain".into() }, ChildOf(player))).id();
    let mut bones = HashMap::new();
    let mut ibms = Vec::new();
    for b in BONES {
        bones.insert(b, world.spawn((Name::new(b), Transform::default(), ChildOf(body))).id());
        ibms.push(skel.bind[b].inverse().into());
    }
    let handle =
        world.resource_mut::<Assets<SkinnedMeshInverseBindposes>>().add(SkinnedMeshInverseBindposes::from(ibms));
    let joints = BONES.iter().map(|b| bones[b]).collect();
    world.spawn((SkinnedMesh { inverse_bindposes: handle, joints }, ChildOf(body)));
    (player, body, bones)
}

fn armor_app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Mesh>()
        .init_asset::<CelMaterial>()
        .init_asset::<SkinnedMeshInverseBindposes>()
        .insert_resource(ArmorLook::embedded().clone())
        .init_resource::<ArmorCache>()
        .add_systems(Update, dress_bodies);
    app
}

fn worn_plates(app: &mut App) -> Vec<(Entity, ArmorPlate)> {
    let mut q = app.world_mut().query::<(&ChildOf, &ArmorPlate)>();
    q.iter(app.world()).map(|(c, p)| (c.parent(), *p)).collect()
}

#[test]
fn the_plates_follow_the_players_gear() {
    let mut app = armor_app();
    let (player, body, bones) = spawn_body(&mut app, ZoneTable { head: 2, torso: 0, arms: 1, legs: 0 });
    app.update();
    let worn = worn_plates(&mut app);
    assert!(worn.iter().any(|(b, p)| *b == bones["head"] && p.zone == Zone::Head && p.tier == 2), "a T2 helmet");
    assert!(worn.iter().any(|(b, p)| *b == bones["lowerarm_l"] && p.zone == Zone::Arms), "forearm guards");
    assert!(!worn.iter().any(|(_, p)| matches!(p.zone, Zone::Torso | Zone::Legs)), "nothing where no cores are");
    assert_eq!(app.world().get::<ArmorWorn>(body), Some(&ArmorWorn(ZoneTable { head: 2, torso: 0, arms: 1, legs: 0 })));
    let head_plates = worn.iter().filter(|(_, p)| p.zone == Zone::Head).count();

    // A core socketed into the torso, the arms' last one dropped: the torso dresses, the arms undress, the helmet stays.
    let helmet: Vec<Entity> = {
        let mut q = app.world_mut().query::<(Entity, &ArmorPlate)>();
        q.iter(app.world()).filter(|(_, p)| p.zone == Zone::Head).map(|(e, _)| e).collect()
    };
    app.world_mut().get_mut::<PlayerLoadout>(player).unwrap().0.halo.tiers =
        ZoneTable { head: 2, torso: 3, arms: 0, legs: 0 };
    app.update();
    let worn = worn_plates(&mut app);
    assert!(worn.iter().any(|(b, p)| *b == bones["spine_03"] && p.zone == Zone::Torso && p.tier == 3), "a T3 chest");
    assert!(!worn.iter().any(|(_, p)| p.zone == Zone::Arms), "the forearm guards are gone");
    assert_eq!(worn.iter().filter(|(_, p)| p.zone == Zone::Head).count(), head_plates);
    assert!(helmet.iter().all(|e| app.world().get_entity(*e).is_ok()), "an unchanged part keeps its plates");

    // No halo at all: bare.
    app.world_mut().get_mut::<PlayerLoadout>(player).unwrap().0.halo.tiers = ZoneTable::splat(0);
    app.update();
    assert!(worn_plates(&mut app).is_empty());
}

#[test]
fn a_body_waits_for_its_skin_before_dressing() {
    let mut app = armor_app();
    let (_, body, _) = spawn_body(&mut app, ZoneTable::splat(4));
    // Its bind matrices not loaded yet: nothing, and it tries again.
    let handles: Vec<_> = {
        let mut q = app.world_mut().query::<&SkinnedMesh>();
        q.iter(app.world()).map(|s| s.inverse_bindposes.clone()).collect()
    };
    let saved = app.world_mut().resource_mut::<Assets<SkinnedMeshInverseBindposes>>().remove(&handles[0]).unwrap();
    app.update();
    assert!(worn_plates(&mut app).is_empty() && app.world().get::<ArmorWorn>(body).is_none());
    let _ = app.world_mut().resource_mut::<Assets<SkinnedMeshInverseBindposes>>().insert(&handles[0], saved);
    app.update();
    assert_eq!(app.world().get::<ArmorWorn>(body), Some(&ArmorWorn(ZoneTable::splat(4))));
    let zones: BTreeSet<Zone> = worn_plates(&mut app).iter().map(|(_, p)| p.zone).collect();
    assert_eq!(zones.len(), 4, "every part dressed");
}

#[test]
fn geo_meshes_keep_flat_faces() {
    let skel = rain_skeleton(Quat::IDENTITY, Vec3::ZERO);
    let p = plates(&skel, "rain", Zone::Head, 4);
    let g: &Geo = p.parts.values().next().unwrap();
    let mesh = g.mesh();
    assert_eq!(mesh.count_vertices(), g.positions.len());
}

/// Writes every tier's plates on one body (its bind pose, as the GLB's mesh stands) to JSON for an offline preview:
/// `ARMOR_PREVIEW_MODEL=r6 ARMOR_PREVIEW_OUT=plates.json cargo test -p val_etf armor_preview -- --ignored`.
#[test]
#[ignore]
fn armor_preview() {
    let model = std::env::var("ARMOR_PREVIEW_MODEL").unwrap_or_else(|_| "r6".into());
    let out = std::env::var("ARMOR_PREVIEW_OUT").expect("ARMOR_PREVIEW_OUT");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/characters");
    let joints = glb_joints(&root.join(&model).join(format!("{model}.glb"))).expect("the GLB, not an LFS pointer");
    let skel = Skeleton::from_inverse_binds(joints.iter().map(|(n, m)| (rig_key(n), *m)));
    let l = look();
    let mut tiers = Vec::new();
    for tier in 1..=4u8 {
        let mut parts = Vec::new();
        for zone in Zone::ALL {
            for ((bone, paint), g) in plates(&skel, &model, zone, tier).parts {
                parts.push(serde_json::json!({
                    "zone": format!("{zone:?}"),
                    "bone": bone,
                    "accent": paint == Paint::Accent,
                    "positions": g.positions.iter().flat_map(|p| p.to_array()).collect::<Vec<_>>(),
                    "normals": g.normals.iter().flat_map(|n| n.to_array()).collect::<Vec<_>>(),
                    "indices": g.indices,
                }));
            }
        }
        let c = crate::render::tier_color(tier);
        tiers.push(serde_json::json!({ "tier": tier, "color": [c.red, c.green, c.blue], "parts": parts }));
    }
    let doc = serde_json::json!({ "model": model, "shell": [l.shell.0, l.shell.1, l.shell.2], "tiers": tiers });
    std::fs::write(&out, serde_json::to_string(&doc).unwrap()).unwrap();
}
