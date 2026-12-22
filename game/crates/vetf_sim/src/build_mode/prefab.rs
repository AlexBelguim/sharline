//! Prefabs (docs/dev/MAP_DATA.md): a reusable group of map items in its own frame, placed in a map's dressing by an
//! instance with a position, a yaw, hidden children and per-child overrides.
//!
//! - **Where they live:** the shared library `assets/prefabs/<category>/<id>.ron` and a map's own
//!   `assets/maps/<map>/prefabs/<id>.ron` (a map's own prefab takes the place of a shared one with the same id).
//! - **A prefab file** is a placements document's lists (blockouts, kit pieces, props, lights, markers, zones,
//!   spawns, extracts, loot spots, decals, clips, paths, areas and other prefabs) with a header: `id` (the file's
//!   name), `name`, `category`, `tags`, `about` and its `size_m` box. Positions are the prefab's own frame: x along
//!   its length, y across, z up, the origin where the instance's `position` puts it.
//! - **An instance** (`prefabs: [(id: "wh_office", prefab: "office_small", position: [..], yaw_deg: 90)]` in a
//!   dressing file) is expanded when the layer loads: every child becomes an ordinary item with the id
//!   `<instance>/<child>`, turned and moved. Expansion is engine-free and the same on every machine, and the expanded
//!   items are what the renderer draws and the collision is built from: one source of truth.
//! - **Overrides:** `overrides: { "desk": (yaw_deg: 30, settings: { "colour": 2 }) }` replaces those fields of the
//!   child (maps merge key by key); `hide: ["plant"]` leaves children out (a nested prefab's child: `"desk/lamp"`).
//!
//! Rules, foliage volumes and loot groups are not allowed inside a prefab yet (an error says so).
use super::scene::place_point;
use super::{BuildError, Placements, all_mode, array3};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// How deep prefabs may nest (a prefab in a prefab in ...): past this it is taken for a loop.
pub const MAX_DEPTH: usize = 8;

/// The id separator between an instance and its children.
pub const SEP: char = '/';

fn is_all(v: &String) -> bool {
    v == "all"
}
fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

/// A prefab placed in a document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PrefabInstance {
    pub id: String,
    /// The prefab's id (its file name).
    pub prefab: String,
    #[serde(deserialize_with = "array3")]
    pub position: [f64; 3],
    #[serde(default, skip_serializing_if = "is_zero")]
    pub yaw_deg: f64,
    /// Children left out, by their id in the prefab.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hide: Vec<String>,
    /// Fields replaced on a child (by its id in the prefab): any field the child's item has.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub overrides: BTreeMap<String, ron::Value>,
    /// A match mode for every child that has none of its own (`"all"`: as each child says).
    #[serde(default = "all_mode", skip_serializing_if = "is_all")]
    pub mode: String,
}

/// A prefab: its header and its items (in its own frame).
#[derive(Debug, Clone, PartialEq)]
pub struct PrefabDef {
    pub id: String,
    pub name: String,
    pub category: String,
    pub tags: Vec<String>,
    pub about: String,
    /// Its box (length, width, height), for the catalog and placement; `None`: not given.
    pub size_m: Option<[f64; 3]>,
    pub content: Placements,
    /// The file it came from.
    pub file: PathBuf,
}

/// The header fields of a prefab file (the rest is a placements document's lists).
const HEADER: [&str; 7] = ["id", "name", "category", "tags", "about", "size_m", "thumbnail"];

impl PrefabDef {
    /// Read a prefab file. `fallback_id` is the file's name (the id when the file does not give one).
    pub fn parse(text: &str, fallback_id: &str, file: &Path) -> Result<Self, BuildError> {
        let shown = file.display();
        let opts = ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
        let value: ron::Value = opts.from_str(text).map_err(|e| BuildError::Ron(format!("{shown}: {e}")))?;
        let ron::Value::Map(map) = value else {
            return Err(BuildError::Invalid(format!("{shown}: a prefab is a (key: value, ..) map")));
        };
        let mut header: BTreeMap<String, ron::Value> = BTreeMap::new();
        let mut rest = ron::Map::new();
        for (k, v) in map.into_iter() {
            let key = match &k {
                ron::Value::String(s) => s.clone(),
                other => return Err(BuildError::Invalid(format!("{shown}: unexpected key {other:?}"))),
            };
            if HEADER.contains(&key.as_str()) {
                header.insert(key, v);
            } else {
                rest.insert(k, v);
            }
        }
        let text_of = |k: &str| -> Result<Option<String>, BuildError> {
            match header.get(k) {
                None => Ok(None),
                Some(ron::Value::String(s)) => Ok(Some(s.clone())),
                Some(other) => Err(BuildError::Invalid(format!("{shown}: {k} must be text, not {other:?}"))),
            }
        };
        let id = text_of("id")?.unwrap_or_else(|| fallback_id.to_string());
        if id != fallback_id {
            return Err(BuildError::Invalid(format!("{shown}: the prefab's id {id:?} is not its file name")));
        }
        let tags = match header.get("tags") {
            None => vec![],
            Some(v) => {
                v.clone().into_rust::<Vec<String>>().map_err(|e| BuildError::Invalid(format!("{shown}: tags: {e}")))?
            }
        };
        let size_m = match header.get("size_m") {
            None => None,
            Some(v) => {
                let s: Vec<f64> =
                    v.clone().into_rust().map_err(|e| BuildError::Invalid(format!("{shown}: size_m: {e}")))?;
                if s.len() != 3 || !s.iter().all(|x| x.is_finite() && *x > 0.0) {
                    return Err(BuildError::Invalid(format!("{shown}: size_m is three positive numbers")));
                }
                Some([s[0], s[1], s[2]])
            }
        };
        rest.insert(ron::Value::String("schema".into()), ron::Value::Number(2u32.into()));
        rest.insert(ron::Value::String("map_id".into()), ron::Value::String(format!("prefab:{id}")));
        // through JSON: a ron::Value has lost RON's implicit `Some` (`dimensions_m: [..]` for an Option), which
        // JSON's Option does not need
        let json = serde_json::to_value(ron::Value::Map(rest)).map_err(|e| BuildError::Ron(format!("{shown}: {e}")))?;
        let content: Placements = serde_json::from_value(json).map_err(|e| BuildError::Ron(format!("{shown}: {e}")))?;
        for (what, n) in [
            ("rules", content.rules.len()),
            ("foliage_volumes", content.foliage_volumes.len()),
            ("loot_groups", content.loot_groups.len()),
        ] {
            if n > 0 {
                return Err(BuildError::Invalid(format!("{shown}: {what} are not supported inside a prefab yet")));
            }
        }
        Ok(Self {
            name: text_of("name")?.unwrap_or_else(|| id.replace('_', " ")),
            category: text_of("category")?.unwrap_or_default(),
            about: text_of("about")?.unwrap_or_default(),
            id,
            tags,
            size_m,
            content,
            file: file.to_path_buf(),
        })
    }
}

/// Every prefab a map can use.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PrefabLibrary {
    pub defs: BTreeMap<String, PrefabDef>,
}

/// The `.ron` files under a folder, in name order (sub-folders too).
fn ron_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        let hidden = p.file_name().is_some_and(|n| n.to_string_lossy().starts_with('.'));
        if hidden {
            continue;
        }
        if p.is_dir() {
            ron_files(&p, out);
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ron")) {
            out.push(p);
        }
    }
}

/// The shared prefab folder.
pub fn shared_dir(assets_root: &Path) -> PathBuf {
    assets_root.join("prefabs")
}

/// A map's own prefab folder.
pub fn map_dir(assets_root: &Path, map: &str) -> PathBuf {
    assets_root.join("maps").join(map).join("prefabs")
}

impl PrefabLibrary {
    /// The shared library and (with `map`) that map's own prefabs. A file that does not load is an error naming it;
    /// two shared prefabs with one id are an error; a map's own prefab replaces a shared one.
    pub fn load(assets_root: &Path, map: Option<&str>) -> Result<Self, BuildError> {
        let mut lib = Self::default();
        let mut shared = Vec::new();
        ron_files(&shared_dir(assets_root), &mut shared);
        for f in shared {
            let def = Self::read(&f)?;
            if let Some(old) = lib.defs.get(&def.id) {
                return Err(BuildError::Invalid(format!(
                    "prefab {} is in two files: {} and {}",
                    def.id,
                    old.file.display(),
                    f.display()
                )));
            }
            lib.defs.insert(def.id.clone(), def);
        }
        if let Some(map) = map {
            let mut own = Vec::new();
            ron_files(&map_dir(assets_root, map), &mut own);
            for f in own {
                let def = Self::read(&f)?;
                lib.defs.insert(def.id.clone(), def);
            }
        }
        Ok(lib)
    }

    fn read(file: &Path) -> Result<PrefabDef, BuildError> {
        let text =
            std::fs::read_to_string(file).map_err(|e| BuildError::Invalid(format!("{}: {e}", file.display())))?;
        let stem = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        PrefabDef::parse(&text, &stem, file)
    }

    /// Every prefab file (shared and the map's), for the live-reload watcher and the hash of what a map loads.
    pub fn files(assets_root: &Path, map: Option<&str>) -> Vec<PathBuf> {
        let mut out = Vec::new();
        ron_files(&shared_dir(assets_root), &mut out);
        if let Some(map) = map {
            ron_files(&map_dir(assets_root, map), &mut out);
        }
        out
    }
}

/// Expand `doc`'s prefab instances into ordinary items (appended to its lists) and empty its `prefabs`. An unknown
/// prefab, a loop, an override of a child that is not there or a field that does not fit is an error naming the
/// instance.
pub fn expand(doc: &mut Placements, lib: &PrefabLibrary) -> Result<(), BuildError> {
    let instances = std::mem::take(&mut doc.prefabs);
    for inst in &instances {
        let part = instantiate(inst, lib, 0, &mut Vec::new())?;
        super::layer::merge(doc, part);
    }
    Ok(())
}

/// One instance's items, in the frame of the document it is placed in.
pub fn instantiate(
    inst: &PrefabInstance,
    lib: &PrefabLibrary,
    depth: usize,
    stack: &mut Vec<String>,
) -> Result<Placements, BuildError> {
    let def = lib.defs.get(&inst.prefab).ok_or_else(|| {
        BuildError::Invalid(format!(
            "prefab instance {}: no prefab {:?} (assets/prefabs/ or the map's prefabs/)",
            inst.id, inst.prefab
        ))
    })?;
    if depth >= MAX_DEPTH || stack.contains(&inst.prefab) {
        return Err(BuildError::Invalid(format!(
            "prefab instance {}: prefab {} contains itself ({})",
            inst.id,
            inst.prefab,
            stack.join(" > ")
        )));
    }
    if inst.id.is_empty() || inst.id.contains(SEP) {
        return Err(BuildError::Invalid(format!("prefab instance {:?}: an id with no {SEP:?} in it", inst.id)));
    }
    stack.push(inst.prefab.clone());
    let mut content = def.content.clone();
    // nested prefabs first, in this prefab's frame
    let nested = std::mem::take(&mut content.prefabs);
    for n in &nested {
        let part = instantiate(n, lib, depth + 1, stack)?;
        super::layer::merge(&mut content, part);
    }
    stack.pop();
    // what the instance changes
    for hidden in &inst.hide {
        if !remove(&mut content, hidden) {
            return Err(BuildError::Invalid(format!(
                "prefab instance {} hides {hidden:?}, which prefab {} does not have",
                inst.id, inst.prefab
            )));
        }
    }
    for (child, fields) in &inst.overrides {
        override_child(&mut content, child, fields).map_err(|e| {
            BuildError::Invalid(format!(
                "prefab instance {} (prefab {}), override of {child:?}: {e}",
                inst.id, inst.prefab
            ))
        })?;
    }
    place(&mut content, inst);
    Ok(content)
}

/// Move every item into the instance's frame and give it its `<instance>/<child>` id.
fn place(c: &mut Placements, inst: &PrefabInstance) {
    let (p, yaw) = (inst.position, inst.yaw_deg);
    let at = |q: [f64; 3]| place_point(q, yaw, p);
    let id = |child: &str| format!("{}{SEP}{child}", inst.id);
    let mode = |m: &mut String| {
        if m == "all" && inst.mode != "all" {
            *m = inst.mode.clone();
        }
    };
    let renamed: BTreeMap<String, String> = c.items().iter().map(|i| (i.id().to_string(), id(i.id()))).collect();
    for x in &mut c.instances {
        x.position = at(x.position);
        x.yaw_deg += yaw;
        x.id = id(&x.id);
    }
    for x in &mut c.player_clips {
        let (lo, hi) = turn_box(x.min, x.max, yaw, p);
        (x.min, x.max) = (lo, hi);
        x.id = id(&x.id);
        mode(&mut x.mode);
    }
    for x in &mut c.spawns {
        x.position = at(x.position);
        x.yaw_deg += yaw;
        x.id = id(&x.id);
        mode(&mut x.mode);
    }
    for x in &mut c.extracts {
        x.position = at(x.position);
        x.yaw_deg += yaw;
        x.id = id(&x.id);
    }
    for x in &mut c.loot_spots {
        x.position = at(x.position);
        // (a fixture is furniture its own map draws: it does not travel with a prefab)
        x.fixture = None;
        x.id = id(&x.id);
        if let Some(container) = &x.container_id
            && let Some(r) = renamed.get(container)
        {
            x.container_id = Some(r.clone());
        }
        mode(&mut x.mode);
    }
    for x in &mut c.decals {
        x.position = at(x.position);
        x.yaw_deg += yaw;
        let n = place_point(x.normal, yaw, [0.0; 3]);
        x.normal = n;
        x.id = id(&x.id);
        mode(&mut x.mode);
    }
    for x in &mut c.blockouts {
        x.position = at(x.position);
        x.yaw_deg += yaw;
        x.id = id(&x.id);
        mode(&mut x.mode);
    }
    for x in &mut c.pieces {
        let z = x.position[2];
        x.position = at(x.position);
        if x.on_ground {
            // an offset from the ground under it, wherever the prefab stands
            x.position[2] = z;
        }
        x.yaw_deg += yaw;
        for q in &mut x.points {
            *q = at(*q);
        }
        for q in &mut x.outline {
            let r = at([q[0], q[1], 0.0]);
            *q = [r[0], r[1]];
        }
        x.id = id(&x.id);
        mode(&mut x.mode);
    }
    for x in &mut c.lights {
        x.position = at(x.position);
        x.yaw_deg += yaw;
        x.id = id(&x.id);
        mode(&mut x.mode);
    }
    for x in &mut c.markers {
        x.position = at(x.position);
        x.yaw_deg += yaw;
        x.id = id(&x.id);
        mode(&mut x.mode);
    }
    for x in &mut c.zones {
        let (centre, size) = (x.centre(), x.size());
        let m = at(centre);
        x.min = std::array::from_fn(|i| m[i] - size[i] * 0.5);
        x.max = std::array::from_fn(|i| m[i] + size[i] * 0.5);
        x.yaw_deg += yaw;
        x.id = id(&x.id);
        mode(&mut x.mode);
    }
    for x in &mut c.machines {
        x.position = x.position.map(at);
        x.id = id(&x.id);
    }
    for x in &mut c.paths {
        for q in &mut x.points {
            *q = at(*q);
        }
        x.id = id(&x.id);
    }
    for x in &mut c.areas {
        for q in &mut x.outline {
            let r = at([q[0], q[1], 0.0]);
            *q = [r[0], r[1]];
        }
        x.id = id(&x.id);
    }
}

/// The axis-aligned box round `lo..hi` turned by `yaw` about the prefab's origin and moved by `by` (exact for
/// quarter turns; a box that turns by another angle grows to hold its corners).
fn turn_box(lo: [f64; 3], hi: [f64; 3], yaw: f64, by: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let mut a = [f64::MAX; 3];
    let mut b = [f64::MIN; 3];
    for k in 0..4 {
        let corner = [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, 0.0];
        let q = place_point(corner, yaw, by);
        for i in 0..2 {
            a[i] = a[i].min(q[i]);
            b[i] = b[i].max(q[i]);
        }
    }
    a[2] = lo[2] + by[2];
    b[2] = hi[2] + by[2];
    // tidy the round-off of a quarter turn
    let snap = |v: f64| (v * 1e6).round() / 1e6;
    (a.map(snap), b.map(snap))
}

/// Take a child (an item, a light, a marker...) out of the prefab's content. With nested prefabs, `"desk/lamp"` is
/// the lamp of the desk instance.
fn remove(c: &mut Placements, id: &str) -> bool {
    let before = count(c);
    c.instances.retain(|x| x.id != id);
    c.player_clips.retain(|x| x.id != id);
    c.spawns.retain(|x| x.id != id);
    c.extracts.retain(|x| x.id != id);
    c.loot_spots.retain(|x| x.id != id);
    c.decals.retain(|x| x.id != id);
    c.blockouts.retain(|x| x.id != id);
    c.pieces.retain(|x| x.id != id);
    c.lights.retain(|x| x.id != id);
    c.markers.retain(|x| x.id != id);
    c.zones.retain(|x| x.id != id);
    c.machines.retain(|x| x.id != id);
    c.paths.retain(|x| x.id != id);
    c.areas.retain(|x| x.id != id);
    // a hidden nested instance takes all its children with it
    let prefix = format!("{id}{SEP}");
    let nested = |x: &str| x.starts_with(&prefix);
    c.blockouts.retain(|x| !nested(&x.id));
    c.pieces.retain(|x| !nested(&x.id));
    c.instances.retain(|x| !nested(&x.id));
    c.lights.retain(|x| !nested(&x.id));
    c.markers.retain(|x| !nested(&x.id));
    c.zones.retain(|x| !nested(&x.id));
    c.decals.retain(|x| !nested(&x.id));
    c.spawns.retain(|x| !nested(&x.id));
    c.loot_spots.retain(|x| !nested(&x.id));
    c.player_clips.retain(|x| !nested(&x.id));
    count(c) != before
}

fn count(c: &Placements) -> usize {
    c.instances.len()
        + c.player_clips.len()
        + c.spawns.len()
        + c.extracts.len()
        + c.loot_spots.len()
        + c.decals.len()
        + c.blockouts.len()
        + c.pieces.len()
        + c.lights.len()
        + c.markers.len()
        + c.zones.len()
        + c.machines.len()
        + c.paths.len()
        + c.areas.len()
}

/// `fields` (an object) merged into a value: objects key by key (recursively), anything else replaced.
pub fn merge_value(into: &mut serde_json::Value, fields: &serde_json::Value) {
    match (into, fields) {
        (serde_json::Value::Object(a), serde_json::Value::Object(b)) => {
            for (k, v) in b {
                match a.get_mut(k) {
                    Some(old) => merge_value(old, v),
                    None => {
                        a.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (slot, v) => *slot = v.clone(),
    }
}

/// Replace fields of one child through its serialized form, so any field of any item can be overridden.
fn override_child(c: &mut Placements, child: &str, fields: &ron::Value) -> Result<(), String> {
    let fields = serde_json::to_value(fields).map_err(|e| e.to_string())?;
    if !fields.is_object() {
        return Err(format!("an override is a (field: value, ..) map, not {fields}"));
    }
    fn apply<T: Serialize + serde::de::DeserializeOwned>(
        item: &mut T,
        fields: &serde_json::Value,
    ) -> Result<(), String> {
        let mut v = serde_json::to_value(&*item).map_err(|e| e.to_string())?;
        merge_value(&mut v, fields);
        *item = serde_json::from_value(v).map_err(|e| e.to_string())?;
        Ok(())
    }
    macro_rules! try_list {
        ($list:expr) => {
            if let Some(x) = $list.iter_mut().find(|x| x.id == child) {
                let id = x.id.clone();
                apply(x, &fields)?;
                if x.id != id {
                    return Err("an override cannot change a child's id".into());
                }
                return Ok(());
            }
        };
    }
    try_list!(c.instances);
    try_list!(c.player_clips);
    try_list!(c.spawns);
    try_list!(c.extracts);
    try_list!(c.loot_spots);
    try_list!(c.decals);
    try_list!(c.blockouts);
    try_list!(c.pieces);
    try_list!(c.lights);
    try_list!(c.markers);
    try_list!(c.zones);
    try_list!(c.machines);
    Err("the prefab has no child with that id".into())
}

/// A prefab file's text made from builder items (the builder's "export selection as prefab", Ctrl+Shift+P): the
/// items moved so the prefab's origin is under their middle on the lowest of them, in the order the file lists them.
/// Foliage volumes are left out (a prefab cannot hold them yet); the second value counts what was left out.
pub fn from_items(items: &[super::EditableItem], id: &str, name: &str) -> Result<(String, usize), BuildError> {
    use super::EditableItem as I;
    if items.is_empty() {
        return Err(BuildError::Invalid("nothing selected".into()));
    }
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
        return Err(BuildError::Invalid(format!("prefab id {id:?}: lowercase letters, digits and _")));
    }
    let pts: Vec<[f64; 3]> = items.iter().map(|i| i.position()).collect();
    let (lo, hi) = pts.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(lo, hi), p| {
        (std::array::from_fn(|k| lo[k].min(p[k])), std::array::from_fn(|k| hi[k].max(p[k])))
    });
    let pivot = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, lo[2]];
    let mv = |p: [f64; 3]| -> [f64; 3] { std::array::from_fn(|k| p[k] - pivot[k]) };
    let mut c = Placements::empty(format!("prefab:{id}"));
    let mut skipped = 0;
    for item in items {
        match item.clone() {
            I::Prop(mut x) => {
                x.position = mv(x.position);
                c.instances.push(x)
            }
            I::Clip(mut x) => {
                (x.min, x.max) = (mv(x.min), mv(x.max));
                c.player_clips.push(x)
            }
            I::Spawn(mut x) => {
                x.position = mv(x.position);
                c.spawns.push(x)
            }
            I::Extract(mut x) => {
                x.position = mv(x.position);
                c.extracts.push(x)
            }
            I::Loot(mut x) => {
                x.position = mv(x.position);
                c.loot_spots.push(x)
            }
            I::Decal(mut x) => {
                x.position = mv(x.position);
                c.decals.push(x)
            }
            I::Blockout(mut x) => {
                x.position = mv(x.position);
                c.blockouts.push(x)
            }
            I::Kit(mut x) => {
                x.position = mv(x.position);
                x.points = x.points.iter().map(|p| mv(*p)).collect();
                x.outline = x.outline.iter().map(|q| [q[0] - pivot[0], q[1] - pivot[1]]).collect();
                c.pieces.push(x)
            }
            I::Foliage(_) => skipped += 1,
        }
    }
    let opts = ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
    let mut body = String::new();
    macro_rules! list {
        ($name:literal, $v:expr) => {
            if !$v.is_empty() {
                body.push_str(&format!("    {}: [\n", $name));
                for x in &$v {
                    let line = opts.to_string(x).map_err(|e| BuildError::Ron(e.to_string()))?;
                    body.push_str(&format!("        {line},\n"));
                }
                body.push_str("    ],\n");
            }
        };
    }
    list!("instances", c.instances);
    list!("player_clips", c.player_clips);
    list!("blockouts", c.blockouts);
    list!("pieces", c.pieces);
    list!("decals", c.decals);
    list!("loot_spots", c.loot_spots);
    list!("spawns", c.spawns);
    list!("extracts", c.extracts);
    let size = [(hi[0] - lo[0]).max(0.1), (hi[1] - lo[1]).max(0.1), (hi[2] - lo[2]).max(0.1)];
    let text = format!(
        "// Exported from the builder (Ctrl+Shift+P): {n} items, origin under their middle on the lowest. Edit freely;\n\
         // place it with `prefabs: [(id: \"my_{id}\", prefab: \"{id}\", position: [x, y, z])]` (docs/dev/MAP_DATA.md).\n\
         (\n    id: {id:?},\n    name: {name:?},\n    category: \"exported\",\n    tags: [],\n    about: \"\",\n\
         \x20   size_m: ({:.2}, {:.2}, {:.2}),\n{body})\n",
        size[0],
        size[1],
        size[2],
        n = items.len() - skipped,
    );
    // what is written must read back as the same prefab
    PrefabDef::parse(&text, id, Path::new(&format!("{id}.ron")))?;
    Ok((text, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn def(id: &str, body: &str) -> PrefabDef {
        PrefabDef::parse(&format!("(id: \"{id}\", name: \"{id}\", {body})"), id, Path::new(&format!("{id}.ron")))
            .unwrap_or_else(|e| panic!("{id}: {e}"))
    }

    fn lib(defs: Vec<PrefabDef>) -> PrefabLibrary {
        PrefabLibrary { defs: defs.into_iter().map(|d| (d.id.clone(), d)).collect() }
    }

    fn doc(prefabs: &str) -> Placements {
        let text = format!("(schema: 2, map_id: \"t\", prefabs: [{prefabs}])");
        ron::Options::default()
            .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
            .from_str(&text)
            .unwrap()
    }

    const DESK: &str = r#"tags: ["office"], size_m: (2, 1, 1),
        pieces: [(id: "crate", kit: "crates", position: [1, 0, 0], dimensions_m: [1, 1, 1])],
        lights: [(id: "lamp", position: [0, 0, 2])],
        markers: [(id: "use", kind: "interact", position: [0.5, 0, 1], reachable: true)]"#;

    #[test]
    fn a_header_and_implicit_options_parse() {
        let d = def("desk", DESK);
        assert_eq!(d.tags, vec!["office".to_string()]);
        assert_eq!(d.size_m, Some([2.0, 1.0, 1.0]));
        assert_eq!(d.content.pieces[0].dimensions_m, Some([1.0, 1.0, 1.0]), "`dimensions_m: [..]` is an implicit Some");
        assert!(PrefabDef::parse("(id: \"other\")", "desk", Path::new("desk.ron")).is_err(), "the id is the file name");
        assert!(PrefabDef::parse("(rules: [(id: \"r\")])", "x", Path::new("x.ron")).is_err());
    }

    #[test]
    fn an_instance_moves_turns_and_renames_its_children() {
        let l = lib(vec![def("desk", DESK)]);
        let mut d = doc(r#"(id: "a", prefab: "desk", position: [10, 20, 0], yaw_deg: 90)"#);
        expand(&mut d, &l).unwrap();
        assert!(d.prefabs.is_empty());
        let c = &d.pieces[0];
        assert_eq!(c.id, "a/crate");
        // (1, 0) turned 90 degrees counter-clockwise is (0, 1)
        assert!((c.position[0] - 10.0).abs() < 1e-9 && (c.position[1] - 21.0).abs() < 1e-9, "{:?}", c.position);
        assert!((c.yaw_deg - 90.0).abs() < 1e-9);
        assert_eq!(d.lights[0].id, "a/lamp");
        assert_eq!(d.markers[0].id, "a/use");
        d.validate().unwrap();
    }

    #[test]
    fn nested_prefabs_hide_and_override_by_path() {
        let l = lib(vec![
            def("desk", DESK),
            def(
                "room",
                r#"prefabs: [(id: "d1", prefab: "desk", position: [0, 0, 0]), (id: "d2", prefab: "desk", position: [3, 0, 0])]"#,
            ),
        ]);
        let mut d = doc(
            r#"(id: "r", prefab: "room", position: [0, 0, 0], hide: ["d1/lamp"], overrides: {"d2/crate": {"dimensions_m": [2, 2, 2]}})"#,
        );
        expand(&mut d, &l).unwrap();
        let ids: Vec<_> = d.lights.iter().map(|x| x.id.as_str()).collect();
        assert_eq!(ids, vec!["r/d2/lamp"], "d1's lamp is hidden");
        let big = d.pieces.iter().find(|p| p.id == "r/d2/crate").unwrap();
        assert_eq!(big.dimensions_m, Some([2.0, 2.0, 2.0]));
        d.validate().unwrap();
    }

    #[test]
    fn mistakes_name_the_instance() {
        let l =
            lib(vec![def("desk", DESK), def("loop", r#"prefabs: [(id: "x", prefab: "loop", position: [0, 0, 0])]"#)]);
        let err = |p: &str| {
            let mut d = doc(p);
            expand(&mut d, &l).unwrap_err().to_string()
        };
        assert!(err(r#"(id: "a", prefab: "nope", position: [0, 0, 0])"#).contains("no prefab"));
        assert!(err(r#"(id: "a", prefab: "loop", position: [0, 0, 0])"#).contains("contains itself"));
        assert!(err(r#"(id: "a", prefab: "desk", position: [0, 0, 0], hide: ["ghost"])"#).contains("ghost"));
        assert!(
            err(r#"(id: "a", prefab: "desk", position: [0, 0, 0], overrides: {"crate": {"id": "x"}})"#).contains("id")
        );
    }

    #[test]
    fn the_shared_library_and_the_dev_map_load() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let l = PrefabLibrary::load(&root, None).unwrap();
        assert!(l.defs.contains_key("office_small") && l.defs.contains_key("rack_run"), "{:?}", l.defs.keys());
        // every shared prefab expands on its own
        for id in l.defs.keys() {
            let mut d = doc(&format!("(id: \"p\", prefab: \"{id}\", position: [0, 0, 0])"));
            expand(&mut d, &l).unwrap_or_else(|e| panic!("{id}: {e}"));
            d.validate().unwrap_or_else(|e| panic!("{id}: {e}"));
        }
        crate::maps::data_map::register_all(&root);
        let base = super::super::layer::load_base(&root, "dev_yard").unwrap().expect("dev_yard has dressing");
        assert!(base.prefabs.is_empty(), "expanded");
        assert!(base.pieces.iter().any(|p| p.id.starts_with("wh_racks_n/")), "the racking is in");
        assert!(base.lights.len() >= 5);
    }

    #[test]
    fn a_selection_exports_as_a_prefab_that_places_back_where_it_was() {
        let l = lib(vec![def("desk", DESK)]);
        let mut d = doc(r#"(id: "a", prefab: "desk", position: [10, 20, 3])"#);
        expand(&mut d, &l).unwrap();
        let items = d.items();
        let (text, skipped) = from_items(&items, "my_desk", "My desk").unwrap();
        assert_eq!(skipped, 0);
        let back = PrefabDef::parse(&text, "my_desk", Path::new("my_desk.ron")).unwrap();
        assert_eq!(back.content.pieces.len(), 1);
        // the one piece is the pivot: at the origin
        assert_eq!(back.content.pieces[0].position, [0.0, 0.0, 0.0]);
        assert!(from_items(&items, "Bad Id", "x").is_err());
        assert!(from_items(&[], "x", "x").is_err());
    }
}
