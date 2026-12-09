//! Drawing placed kit pieces (MAP_KIT.md 1.4): the map is cut into chunks of `kit.ron` `chunk_m`; a piece belongs to
//! the chunk of its pivot, and each chunk is one [`ArtMesh`] (so one Bevy mesh per paint). A piece's own mesh is
//! built once per (kit id, size, settings, seed) and shared ([`PieceCache`]); a change of the map's data rebuilds
//! only the chunks whose pieces changed ([`KitDraw::update`]).

use super::{Anchor, KitArt, KitOut, LightSpot, bake, build_local, find};
use crate::harbour::mesh::ArtMesh;
use bevy::math::{DMat4, Mat4};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use vetf_sim::kit::{Catalog, Detail, Env, PlacedPiece, fnv};

/// Built pieces by what they depend on. It lives across reloads.
#[derive(Default)]
pub struct PieceCache {
    built: HashMap<u64, Arc<KitOut>>,
    /// How many meshes were built (not found in the cache) so far.
    pub builds: usize,
}

impl PieceCache {
    pub fn get(&mut self, piece: &PlacedPiece, kit: &[KitArt], catalog: &Catalog, env: &Env) -> Arc<KitOut> {
        let env_key = fnv(format!("{env:?}").as_bytes(), 3);
        let art = piece.drawn.as_deref().and_then(|id| find(kit, id));
        // a prop and the request box are the same whatever the seed
        let seeded = matches!(art.map(|a| a.build), Some(super::KitBuild::Code(_)));
        let key = piece.mesh_key(seeded) ^ env_key.rotate_left(17);
        if let Some(out) = self.built.get(&key) {
            return out.clone();
        }
        self.builds += 1;
        let out = Arc::new(build_local(art, &piece.ctx(env, Detail::Full), &catalog.kit.request));
        self.built.insert(key, out.clone());
        out
    }

    pub fn len(&self) -> usize {
        self.built.len()
    }

    pub fn is_empty(&self) -> bool {
        self.built.is_empty()
    }
}

/// One chunk's pieces, baked.
#[derive(Default, Clone)]
pub struct Chunk {
    /// Of its pieces' content: unchanged means nothing to rebuild.
    pub hash: u64,
    pub pieces: usize,
    pub mesh: ArtMesh,
    /// The pieces' lights and anchors in the design world.
    pub lights: Vec<LightSpot>,
    pub anchors: Vec<(String, Anchor)>,
}

/// What an update did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diff {
    /// Chunks built or rebuilt.
    pub rebuilt: Vec<(i32, i32)>,
    /// Chunks that have no pieces any more.
    pub removed: Vec<(i32, i32)>,
}

impl Diff {
    pub fn is_empty(&self) -> bool {
        self.rebuilt.is_empty() && self.removed.is_empty()
    }
}

/// The kit pieces of the level on screen, by chunk.
#[derive(Default)]
pub struct KitDraw {
    pub chunks: BTreeMap<(i32, i32), Chunk>,
    pub cache: PieceCache,
}

/// A piece's design matrix for the mesh (single precision is plenty inside a map).
fn matrix(piece: &PlacedPiece) -> Mat4 {
    DMat4::from_cols_array(&piece.matrix).as_mat4()
}

impl KitDraw {
    /// Bring the chunks in line with `placed`: a chunk whose pieces are as they were is left alone.
    pub fn update(&mut self, placed: &[PlacedPiece], kit: &[KitArt], catalog: &Catalog, env: &Env) -> Diff {
        let chunk_m = catalog.kit.chunk_m;
        let mut by_chunk: BTreeMap<(i32, i32), Vec<&PlacedPiece>> = BTreeMap::new();
        for p in placed {
            by_chunk.entry(p.chunk(chunk_m)).or_default().push(p);
        }
        let mut diff = Diff::default();
        let gone: Vec<(i32, i32)> = self.chunks.keys().filter(|c| !by_chunk.contains_key(c)).copied().collect();
        for c in gone {
            self.chunks.remove(&c);
            diff.removed.push(c);
        }
        let env_key = fnv(format!("{env:?}").as_bytes(), 3);
        for (c, pieces) in by_chunk {
            let mut bytes = Vec::with_capacity(pieces.len() * 8 + 8);
            bytes.extend_from_slice(&env_key.to_le_bytes());
            for p in &pieces {
                bytes.extend_from_slice(&p.content_hash().to_le_bytes());
            }
            let hash = fnv(&bytes, 4);
            if self.chunks.get(&c).is_some_and(|old| old.hash == hash) {
                continue;
            }
            let mut chunk = Chunk { hash, pieces: pieces.len(), ..Default::default() };
            for p in pieces {
                let local = self.cache.get(p, kit, catalog, env);
                let m = matrix(p);
                bake(&local.mesh, m, &mut chunk.mesh);
                chunk
                    .lights
                    .extend(local.lights.iter().map(|l| LightSpot { pos: m.transform_point3(l.pos), ..l.clone() }));
                chunk.anchors.extend(
                    local
                        .anchors
                        .iter()
                        .map(|a| (p.id.clone(), Anchor { pos: m.transform_point3(a.pos), ..a.clone() })),
                );
            }
            self.chunks.insert(c, chunk);
            diff.rebuilt.push(c);
        }
        diff
    }

    /// One piece's mesh in the world and its pivot there (Bevy's frame): a moving part (a piece with a `mover` id)
    /// is drawn on its own, not in a chunk, so the game can move it.
    pub fn piece_alone(
        &mut self,
        piece: &PlacedPiece,
        kit: &[KitArt],
        catalog: &Catalog,
        env: &Env,
    ) -> (ArtMesh, bevy::math::Vec3) {
        let local = self.cache.get(piece, kit, catalog, env);
        let mut mesh = ArtMesh::default();
        bake(&local.mesh, matrix(piece), &mut mesh);
        let [x, y, z] = piece.pivot().map(|v| v as f32);
        (mesh, crate::harbour::mesh::to_bevy(bevy::math::Vec3::new(x, y, z)))
    }

    pub fn triangles(&self) -> usize {
        self.chunks.values().map(|c| c.mesh.triangles()).sum()
    }
}
