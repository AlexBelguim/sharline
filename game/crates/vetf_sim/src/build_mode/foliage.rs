//! Editable envelopes for the existing foliage system. This module creates data
//! and matching convex collision; it does not create leaf cards or modify a kit.
//!
//! It also finds the hedge proxies of placed catalog props ([`prop_foliage`]): the renderer hides those meshes and
//! grows a leaf shell in their bounds, so every placed proxy needs an envelope here.
use super::collision::{
    Aabb, ConvexVolume, design_basis, design_to_bevy_matrix, glb_json_file, glb_nodes, instance_design_matrix,
};
use super::{BuildError, Placements, PropCatalog, array3, asset_path, finite};
use glam::{DMat4, DVec3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum FoliageKind {
    #[default]
    Hedge,
    Bush,
    Tree,
    Climber,
}
impl FoliageKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hedge => "hedge",
            Self::Bush => "bush",
            Self::Tree => "tree",
            Self::Climber => "climber",
        }
    }
    pub fn phys(self) -> &'static str {
        match self {
            Self::Hedge | Self::Bush => "foliage_dense",
            Self::Tree | Self::Climber => "foliage_thin",
        }
    }
}
impl From<FoliageKind> for String {
    fn from(value: FoliageKind) -> Self {
        value.as_str().into()
    }
}
impl TryFrom<String> for FoliageKind {
    type Error = String;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            "hedge" => Ok(Self::Hedge),
            "bush" => Ok(Self::Bush),
            "tree" => Ok(Self::Tree),
            "climber" => Ok(Self::Climber),
            _ => Err(format!("Unknown foliage kind {value}")),
        }
    }
}
fn dimensions() -> [f64; 3] {
    [2.0, 1.0, 2.0]
}
fn density() -> f64 {
    1.0
}
fn tint() -> String {
    "sage_hedge".into()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FoliageVolume {
    pub id: String,
    #[serde(default)]
    pub kind: FoliageKind,
    /// Ground-centre pivot in design world XYZ metres; Z is the envelope bottom.
    #[serde(default, deserialize_with = "array3")]
    pub position: [f64; 3],
    #[serde(default)]
    pub yaw_deg: f64,
    /// Local X run width, local Y depth and Z height. All must be positive/finite.
    #[serde(default = "dimensions", deserialize_with = "array3")]
    pub dimensions_m: [f64; 3],
    /// Nonnegative multiplier for existing leaf density; zero retains the envelope.
    #[serde(default = "density")]
    pub density: f64,
    /// Existing foliage palette token, carried unchanged to the renderer adapter.
    #[serde(default = "tint")]
    pub tint: String,
    #[serde(default)]
    pub locked: bool,
    #[serde(default = "super::all_mode")]
    pub mode: String,
}
impl FoliageVolume {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            kind: FoliageKind::default(),
            position: [0.; 3],
            yaw_deg: 0.,
            dimensions_m: dimensions(),
            density: density(),
            tint: tint(),
            locked: false,
            mode: super::all_mode(),
        }
    }
    pub fn validate(&self) -> Result<(), BuildError> {
        finite(&self.position)?;
        finite(&self.dimensions_m)?;
        finite(&[self.yaw_deg, self.density])?;
        if self.id.is_empty() || self.dimensions_m.iter().any(|v| *v <= 0.) || self.density < 0. || self.tint.is_empty()
        {
            return Err(BuildError::Invalid(format!(
                "Foliage {} needs a stable id, positive dimensions, nonnegative density and tint",
                self.id
            )));
        }
        Ok(())
    }
    /// Explicit caller-controlled conversion; no kit volume is automatically copied.
    pub fn from_authoring_aabb(
        id: impl Into<String>,
        kind: FoliageKind,
        aabb: &Aabb,
        density: f64,
        tint: String,
    ) -> Result<Self, BuildError> {
        finite(&aabb.min)?;
        finite(&aabb.max)?;
        let mut volume = Self::new(id);
        volume.kind = kind;
        volume.position = [(aabb.min[0] + aabb.max[0]) / 2., (aabb.min[1] + aabb.max[1]) / 2., aabb.min[2]];
        volume.dimensions_m = std::array::from_fn(|k| aabb.max[k] - aabb.min[k]);
        volume.density = density;
        volume.tint = tint;
        volume.validate()?;
        Ok(volume)
    }
}

/// Adapter output for the existing mesh builders: generate within the local Bevy
/// bounds and apply transform_bevy. world_bounds_bevy is broad-phase information;
/// it must not replace the rotated convex collider or inflate the rendered hedge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FoliageExport {
    pub id: String,
    pub kind: FoliageKind,
    pub position_design: [f64; 3],
    pub dimensions_m: [f64; 3],
    pub yaw_deg: f64,
    pub density: f64,
    pub tint: String,
    pub locked: bool,
    pub mode: String,
    pub local_bounds_bevy: Aabb,
    /// Column-major affine transform, including document origin and positive Y yaw.
    pub transform_bevy: [f64; 16],
    pub world_bounds_bevy: Aabb,
    pub collision: ConvexVolume,
}

pub fn export_foliage(document: &Placements, active_mode: Option<&str>) -> Result<Vec<FoliageExport>, BuildError> {
    document.validate()?;
    let mut volumes = document
        .foliage_volumes
        .iter()
        .filter(|v| active_mode.is_none_or(|m| v.mode == "all" || v.mode == m))
        .collect::<Vec<_>>();
    volumes.sort_by(|a, b| a.id.cmp(&b.id));
    let mut result = vec![];
    for volume in volumes {
        let [width, depth, height] = volume.dimensions_m;
        let (rx, ry) = (width / 2., depth / 2.);
        let vertices = vec![
            [-rx, -ry, 0.],
            [rx, -ry, 0.],
            [rx, ry, 0.],
            [-rx, ry, 0.],
            [-rx, -ry, height],
            [rx, -ry, height],
            [rx, ry, height],
            [-rx, ry, height],
        ];
        let planes = vec![
            [-1., 0., 0., rx],
            [1., 0., 0., rx],
            [0., -1., 0., ry],
            [0., 1., 0., ry],
            [0., 0., -1., 0.],
            [0., 0., 1., height],
        ];
        let local = ConvexVolume {
            name: format!("COL_FOL_{}_{}", volume.kind.as_str(), volume.id),
            phys: volume.kind.phys().into(),
            kind: "solid".into(),
            walkable: true,
            planes,
            vertices,
            aabb: Aabb { min: [-rx, -ry, 0.], max: [rx, ry, height] },
            thickness_m: width.min(depth).min(height),
            parent: None,
            extras: BTreeMap::from([
                ("editable_id".into(), volume.id.clone().into()),
                ("foliage".into(), volume.kind.as_str().into()),
                ("density".into(), volume.density.into()),
                ("tint".into(), volume.tint.clone().into()),
                ("mode".into(), volume.mode.clone().into()),
            ]),
        };
        let local_design = DMat4::from_translation(DVec3::from_array(volume.position))
            * DMat4::from_rotation_z(volume.yaw_deg.to_radians());
        let world_design_to_bevy = design_to_bevy_matrix(document.origin) * local_design;
        let collision = local.transformed(world_design_to_bevy)?;
        // The renderer builds in local Bevy axes; remove the source design basis.
        let transform = world_design_to_bevy * design_basis().inverse();
        result.push(FoliageExport {
            id: volume.id.clone(),
            kind: volume.kind,
            position_design: volume.position,
            dimensions_m: volume.dimensions_m,
            yaw_deg: volume.yaw_deg,
            density: volume.density,
            tint: volume.tint.clone(),
            locked: volume.locked,
            mode: volume.mode.clone(),
            local_bounds_bevy: Aabb { min: [-rx, 0., -ry], max: [rx, height, ry] },
            transform_bevy: transform.to_cols_array(),
            world_bounds_bevy: collision.aabb.clone(),
            collision,
        });
    }
    Ok(result)
}

/// Whether the renderer draws a mesh as a leaf shell and hides the mesh itself: the v3 foliage proxies (`FOL_*`
/// with an `M_V3_FoliageProxy*` material) and the original Showhome's hedge and arbour boxes. In a placed prop it is
/// hidden only when [`prop_foliage`] gave it an envelope.
pub fn is_hedge_proxy(mesh: &str, material: &str) -> bool {
    (mesh.starts_with("FOL_") && material.starts_with("M_V3_FoliageProxy"))
        || ((mesh.starts_with("PROP_Hedge") || mesh.starts_with("PROP_Arbour"))
            && matches!(material, "M_Hedge" | "M_Vine"))
}

/// A hedge proxy's kind: `FOL_<kind>_*` names it, the old arbour vine is a climber, the rest are hedges.
pub fn proxy_kind(mesh: &str, material: &str) -> FoliageKind {
    match mesh.strip_prefix("FOL_").and_then(|rest| rest.split('_').next()) {
        Some(kind) => FoliageKind::try_from(kind.to_string()).unwrap_or(FoliageKind::Hedge),
        None if material == "M_Vine" => FoliageKind::Climber,
        None => FoliageKind::Hedge,
    }
}

/// A hedge proxy in a GLB: its mesh's name, material, kind and bounds in its node's frame, and the node's matrix in the scene.
#[derive(Debug, Clone, PartialEq)]
pub struct GlbHedgeProxy {
    pub mesh: String,
    /// The material of its (first) proxy primitive.
    pub material: String,
    pub kind: FoliageKind,
    pub bounds: Aabb,
    pub node: DMat4,
}

/// The hedge proxies ([`is_hedge_proxy`]) of a GLB's JSON chunk, one per mesh node, with the bounds of its proxy
/// primitives (the glTF accessors' min/max).
pub fn glb_hedge_proxies(json: serde_json::Value) -> Result<Vec<GlbHedgeProxy>, BuildError> {
    #[derive(Deserialize)]
    struct Doc {
        #[serde(default)]
        meshes: Vec<Mesh>,
        #[serde(default)]
        materials: Vec<Named>,
        #[serde(default)]
        accessors: Vec<Accessor>,
    }
    #[derive(Deserialize)]
    struct Mesh {
        #[serde(default)]
        name: String,
        primitives: Vec<Primitive>,
    }
    #[derive(Deserialize)]
    struct Primitive {
        attributes: BTreeMap<String, usize>,
        material: Option<usize>,
    }
    #[derive(Deserialize)]
    struct Named {
        #[serde(default)]
        name: String,
    }
    #[derive(Deserialize)]
    struct Accessor {
        min: Option<Vec<f64>>,
        max: Option<Vec<f64>>,
    }
    let doc: Doc = serde_json::from_value(json.clone())?;
    let mut result = vec![];
    for node in glb_nodes(json)? {
        let Some(mesh) =
            node.mesh.map(|m| doc.meshes.get(m).ok_or_else(|| BuildError::Invalid("GLB mesh index".into())))
        else {
            continue;
        };
        let mesh = mesh?;
        let mut bounds: Option<(DVec3, DVec3, String)> = None;
        for p in &mesh.primitives {
            let material = p.material.and_then(|m| doc.materials.get(m)).map_or("", |m| m.name.as_str());
            if !is_hedge_proxy(&mesh.name, material) {
                continue;
            }
            let accessor = p.attributes.get("POSITION").and_then(|&a| doc.accessors.get(a));
            let (Some(min), Some(max)) =
                (accessor.and_then(|a| a.min.as_deref()), accessor.and_then(|a| a.max.as_deref()))
            else {
                return Err(BuildError::Invalid(format!("Hedge proxy {} has no position bounds", mesh.name)));
            };
            let (min, max) = (DVec3::from_slice(min), DVec3::from_slice(max));
            bounds = Some(match bounds {
                Some((lo, hi, m)) => (lo.min(min), hi.max(max), m),
                None => (min, max, material.to_string()),
            });
        }
        if let Some((min, max, material)) = bounds {
            result.push(GlbHedgeProxy {
                mesh: mesh.name.clone(),
                kind: proxy_kind(&mesh.name, &material),
                material,
                bounds: Aabb { min: min.to_array(), max: max.to_array() },
                node: node.world,
            });
        }
    }
    Ok(result)
}

/// A hedge proxy of a placed catalog prop, with the envelope its leaf shell grows in.
#[derive(Debug, Clone, PartialEq)]
pub struct PropFoliage {
    pub instance_id: String,
    /// The proxy's glTF mesh name (its `GltfMeshName` at runtime).
    pub mesh: String,
    pub kind: FoliageKind,
    /// The proxy's bounds in its node's frame (glTF axes, which are Bevy's).
    pub local_bounds_bevy: Aabb,
    /// Column-major: the node's frame to the Bevy world (the document origin, the instance's pose, the node).
    pub transform_bevy: [f64; 16],
}

/// The hedge proxies of every placed prop in `active_mode` (`None`: every mode), by instance id, then file order.
/// Reads only the JSON chunk of each prop's GLB, once per prop.
pub fn prop_foliage(
    assets_root: &Path,
    catalog: &PropCatalog,
    placements: &Placements,
    active_mode: Option<&str>,
) -> Result<Vec<PropFoliage>, BuildError> {
    let mut instances = placements
        .instances
        .iter()
        .filter(|p| active_mode.is_none_or(|m| p.mode == "all" || p.mode == m))
        .collect::<Vec<_>>();
    instances.sort_by(|a, b| a.id.cmp(&b.id));
    let mut proxies: BTreeMap<String, Vec<GlbHedgeProxy>> = BTreeMap::new();
    let mut result = vec![];
    for instance in instances {
        let descriptor = catalog.get(&instance.prop_id)?;
        if !proxies.contains_key(&descriptor.glb) {
            let json = glb_json_file(&asset_path(assets_root, Path::new(&descriptor.glb))?)?;
            proxies.insert(descriptor.glb.clone(), glb_hedge_proxies(json)?);
        }
        let world =
            design_to_bevy_matrix(placements.origin) * instance_design_matrix(instance) * design_basis().inverse();
        for proxy in &proxies[&descriptor.glb] {
            result.push(PropFoliage {
                instance_id: instance.id.clone(),
                mesh: proxy.mesh.clone(),
                kind: proxy.kind,
                local_bounds_bevy: proxy.bounds.clone(),
                transform_bevy: (world * proxy.node).to_cols_array(),
            });
        }
    }
    Ok(result)
}

/// Read an authoring foliage.json into proposed editable records, only when a
/// caller explicitly requests migration. The source kit/file is never modified.
pub fn import_authoring_foliage(json: &str, id_prefix: &str) -> Result<Vec<FoliageVolume>, BuildError> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Source {
        Versioned { schema: u32, volumes: Vec<SourceVolume> },
        Legacy(Vec<SourceVolume>),
    }
    #[derive(Deserialize)]
    struct SourceVolume {
        name: String,
        foliage: FoliageKind,
        aabb: Aabb,
        #[serde(default = "density")]
        density: f64,
        #[serde(default = "tint")]
        tint: String,
    }
    if id_prefix.is_empty() {
        return Err(BuildError::Invalid("Editable foliage import needs an explicit id prefix".into()));
    }
    let source: Source = serde_json::from_str(json)?;
    let volumes = match source {
        Source::Versioned { schema: 1, volumes } | Source::Legacy(volumes) => volumes,
        Source::Versioned { .. } => return Err(BuildError::Invalid("Unsupported authoring foliage schema".into())),
    };
    let mut result = vec![];
    let mut ids = std::collections::BTreeSet::new();
    for v in volumes {
        let id = format!("{id_prefix}{}", v.name);
        if !ids.insert(id.clone()) {
            return Err(BuildError::Invalid("Duplicate authoring foliage name".into()));
        }
        result.push(FoliageVolume::from_authoring_aabb(id, v.foliage, &v.aabb, v.density, v.tint)?);
    }
    Ok(result)
}
