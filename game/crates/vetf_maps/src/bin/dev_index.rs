//! The machine-readable indexes for agents and the browsable catalog (`docs/dev/INDEX.md`): every map, sector file,
//! kit piece, prop, prefab, material id, named camera and dev command, with sizes, collision, materials and
//! triangle budgets, so an agent finds what to place without reading Rust. No renderer: about a second.
//!
//!   cd game && cargo run -p vetf_maps --bin dev_index                 (writes game/index/*.json and catalog.html)
//!   ... -- --out <dir>                                                (somewhere else)
//!   ... -- --thumb-job <file.ron>                                     (a capture job for the kit pieces with no
//!                                                                      thumbnail yet: kit sheets, docs/dev/INDEX.md)
//!
//! The output folder is generated (ignored by git): run it again after changing the kit, the prefabs or a map.
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use vetf_sim::build_mode::prefab::{PrefabLibrary, map_dir};
use vetf_sim::build_mode::{Placements, PropCatalog, layer, scene_check};
use vetf_sim::kit::Catalog;

/// Where kit thumbnails are kept (capture's kit sheets copied there, `<id>.png`), relative to the repo.
const KIT_THUMBS: &str = "art/mocks/kit/thumbs";

fn main() -> ExitCode {
    let game = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut assets = game.join("assets");
    let mut out = game.join("index");
    let mut thumb_job: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--out" => out = args.next().map(PathBuf::from).unwrap_or(out),
            "--assets" => assets = args.next().map(PathBuf::from).unwrap_or(assets),
            "--thumb-job" => thumb_job = args.next().map(PathBuf::from),
            "-h" | "--help" => {
                println!("dev_index [--out <dir>] [--assets <dir>] [--thumb-job <file.ron>]");
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("dev_index: unknown argument {other}");
                return ExitCode::from(2);
            }
        }
    }
    vetf_maps::register();
    vetf_sim::maps::data_map::register_all(&assets);
    let repo = game.join("..");
    let started = std::time::Instant::now();
    let catalog = match Catalog::try_load(&assets) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("data/kit does not load: {e}");
            return ExitCode::from(2);
        }
    };
    let kit = kit_index(&catalog, &repo);
    let props = props_index(&assets);
    let (prefabs, prefab_problems) = prefab_index(&assets);
    let (maps, sectors, cameras) = map_index(&assets);
    let materials = material_index(&assets);
    let commands = commands();
    let summary = json!({
        "generated_by": "cargo run -p vetf_maps --bin dev_index",
        "maps": maps.as_array().map_or(0, Vec::len),
        "sectors": sectors.as_array().map_or(0, Vec::len),
        "kit_pieces": kit.as_array().map_or(0, Vec::len),
        "props": props.as_array().map_or(0, Vec::len),
        "prefabs": prefabs.as_array().map_or(0, Vec::len),
        "prefab_problems": prefab_problems,
        "files": ["maps.json", "sectors.json", "kit.json", "props.json", "prefabs.json", "materials.json",
                  "cameras.json", "commands.json", "catalog.html"],
    });
    // generated: git leaves the folder alone (its own ignore file, so no shared .gitignore changes)
    if let Err(e) = std::fs::create_dir_all(&out).and_then(|_| std::fs::write(out.join(".gitignore"), "*\n")) {
        eprintln!("{}: {e}", out.display());
        return ExitCode::from(2);
    }
    let files: [(&str, &Value); 9] = [
        ("index.json", &summary),
        ("maps.json", &maps),
        ("sectors.json", &sectors),
        ("kit.json", &kit),
        ("props.json", &props),
        ("prefabs.json", &prefabs),
        ("materials.json", &materials),
        ("cameras.json", &cameras),
        ("commands.json", &commands),
    ];
    for (name, v) in files {
        let text = serde_json::to_string_pretty(v).expect("json");
        if let Err(e) = std::fs::write(out.join(name), text) {
            eprintln!("{name}: {e}");
            return ExitCode::from(2);
        }
    }
    let html = catalog_html(&kit, &props, &prefabs, &maps, &out, &repo, &assets);
    if let Err(e) = std::fs::write(out.join("catalog.html"), html) {
        eprintln!("catalog.html: {e}");
        return ExitCode::from(2);
    }
    if let Some(job) = thumb_job {
        let missing: Vec<String> = kit
            .as_array()
            .into_iter()
            .flatten()
            .filter(|p| p["thumbnail"].is_null() && !p["draft"].as_bool().unwrap_or(false))
            .filter_map(|p| p["id"].as_str().map(str::to_string))
            .collect();
        let text = format!(
            "// Kit sheets for the pieces with no thumbnail yet (dev_index --thumb-job). Run:\n//   node tools/capture_job.mjs {}\n// then copy each <id>.png into {KIT_THUMBS}/.\n(map: \"kit_bench\", kit_sheet: (ids: {:?}))\n",
            job.display(),
            missing
        );
        if let Err(e) = std::fs::write(&job, text) {
            eprintln!("{}: {e}", job.display());
            return ExitCode::from(2);
        }
        eprintln!("thumbnail job: {} ({} pieces)", job.display(), missing.len());
    }
    eprintln!(
        "index: {} ({} maps, {} sectors, {} kit pieces, {} props, {} prefabs) in {:.2} s",
        out.display(),
        summary["maps"],
        summary["sectors"],
        summary["kit_pieces"],
        summary["props"],
        summary["prefabs"],
        started.elapsed().as_secs_f32()
    );
    ExitCode::SUCCESS
}

fn kit_index(catalog: &Catalog, repo: &Path) -> Value {
    let pieces: Vec<Value> = catalog
        .pieces
        .values()
        .map(|p| {
            let thumb = repo.join(KIT_THUMBS).join(format!("{}.png", p.id));
            json!({
                "id": p.id,
                "name": p.name,
                "group": p.group,
                "about": p.about,
                "place": format!("{:?}", p.place).to_ascii_lowercase(),
                "size_m": { "default": p.size.default, "min": p.size.min, "max": p.size.max },
                "collision": serde_json::to_value(&p.collision).unwrap_or(Value::Null),
                "materials": p.parts.iter().map(|x| json!({"part": x.name, "phys": x.phys, "clip": x.clip})).collect::<Vec<_>>(),
                "settings": p.settings.iter().map(|s| serde_json::to_value(s).unwrap_or(Value::Null)).collect::<Vec<_>>(),
                "budget_tris": p.budget_tris,
                "natural": catalog.is_natural(p),
                "sight_cover": p.sight_cover,
                "draft": p.draft,
                "aliases": p.aliases,
                "thumbnail": thumb.is_file().then(|| format!("{KIT_THUMBS}/{}.png", p.id)),
                "place_as": format!("(id: \"my_{0}\", kit: \"{0}\", position: [x, y, 0], yaw_deg: 0)", p.id),
            })
        })
        .collect();
    Value::Array(pieces)
}

fn props_index(assets: &Path) -> Value {
    let Ok(cat) = PropCatalog::load(&assets.join("props/catalog.json")) else { return json!([]) };
    Value::Array(
        cat.props
            .iter()
            .map(|p| {
                let thumb = format!("props/_thumbs/{}.png", p.id);
                json!({
                    "id": p.id,
                    "category": p.category,
                    "tags": p.tags,
                    "size_m": p.size_m,
                    "glb": p.glb,
                    "lod1": p.lod1,
                    "collision": p.collision,
                    "loot_slots": p.loot_slots,
                    "thumbnail": assets.join(&thumb).is_file().then(|| format!("game/assets/{thumb}")),
                    "place_as": format!("instances: [(id: \"my_{0}\", prop_id: \"{0}\", position: [x, y, 0], yaw_deg: 0)]", p.id),
                })
            })
            .collect(),
    )
}

/// Counts of a document's lists, for the indexes.
fn counts(d: &Placements) -> Value {
    json!({
        "pieces": d.pieces.len(), "rules": d.rules.len(), "blockouts": d.blockouts.len(), "props": d.instances.len(),
        "clips": d.player_clips.len(), "spawns": d.spawns.len(), "extracts": d.extracts.len(),
        "loot_spots": d.loot_spots.len(), "decals": d.decals.len(), "prefabs": d.prefabs.len(),
        "lights": d.lights.len(), "markers": d.markers.len(), "zones": d.zones.len(), "machines": d.machines.len(),
    })
}

fn prefab_index(assets: &Path) -> (Value, Vec<String>) {
    let mut problems = Vec::new();
    let mut out = Vec::new();
    let mut add = |lib: PrefabLibrary, owner: Option<&str>| {
        for def in lib.defs.values() {
            let rel = def.file.strip_prefix(assets).unwrap_or(&def.file).to_string_lossy().replace('\\', "/");
            out.push(json!({
                "id": def.id,
                "name": def.name,
                "category": def.category,
                "tags": def.tags,
                "about": def.about,
                "size_m": def.size_m,
                "file": format!("game/assets/{rel}"),
                "map": owner,
                "uses": def.content.prefabs.iter().map(|p| p.prefab.clone()).collect::<Vec<_>>(),
                "contents": counts(&def.content),
                "ids": scene_check::scene_ids(&def.content),
                "place_as": format!("prefabs: [(id: \"my_{0}\", prefab: \"{0}\", position: [x, y, 0], yaw_deg: 0)]", def.id),
            }));
        }
    };
    match PrefabLibrary::load(assets, None) {
        Ok(lib) => add(lib, None),
        Err(e) => problems.push(e.to_string()),
    }
    for map in map_folders(assets) {
        if !map_dir(assets, &map).is_dir() {
            continue;
        }
        match PrefabLibrary::load(assets, Some(&map)) {
            Ok(mut lib) => {
                lib.defs.retain(|_, d| d.file.starts_with(map_dir(assets, &map)));
                add(lib, Some(&map));
            }
            Err(e) => problems.push(e.to_string()),
        }
    }
    (Value::Array(out), problems)
}

fn map_folders(assets: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(assets.join("maps"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .collect();
    v.sort();
    v
}

/// A document's design-frame box from its items' positions.
fn bounds(d: &Placements) -> Option<([f64; 3], [f64; 3])> {
    let mut pts: Vec<[f64; 3]> = d.items().iter().map(|i| i.position()).collect();
    pts.extend(d.lights.iter().map(|l| l.position));
    pts.extend(d.markers.iter().map(|m| m.position));
    pts.extend(d.prefabs.iter().map(|p| p.position));
    pts.extend(d.zones.iter().flat_map(|z| [z.min, z.max]));
    let first = *pts.first()?;
    Some(pts.iter().fold((first, first), |(lo, hi), p| {
        (std::array::from_fn(|k| lo[k].min(p[k])), std::array::from_fn(|k| hi[k].max(p[k])))
    }))
}

fn map_index(assets: &Path) -> (Value, Value, Value) {
    let mut maps = Vec::new();
    let mut sectors = Vec::new();
    let mut cameras = Vec::new();
    let mut ids: Vec<String> = vetf_sim::maps::registry::ids().into_iter().map(str::to_string).collect();
    for m in map_folders(assets) {
        if !ids.contains(&m) {
            ids.push(m);
        }
    }
    ids.sort();
    ids.dedup();
    for id in ids {
        let def = vetf_sim::maps::registry::get(&id);
        let folder = assets.join("maps").join(&id);
        let files = layer::base_files(assets, &id);
        let data_map = folder.join("map.ron").is_file();
        for f in &files {
            let text = std::fs::read_to_string(f).unwrap_or_default();
            let doc = ron::Options::default()
                .with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME)
                .from_str::<Placements>(&text);
            let rel = f.strip_prefix(assets).unwrap_or(f).to_string_lossy().replace('\\', "/");
            sectors.push(match doc {
                Ok(d) => json!({
                    "map": id,
                    "file": format!("game/assets/{rel}"),
                    "stem": f.file_stem().map(|s| s.to_string_lossy().into_owned()),
                    "name": d.sector.as_ref().map(|s| s.name.clone()),
                    "about": d.sector.as_ref().map(|s| s.about.clone()),
                    "bounds_design": bounds(&d).map(|(lo, hi)| json!({"min": lo, "max": hi})),
                    "contents": counts(&d),
                    "prefab_instances": d.prefabs.iter().map(|p| json!({"id": p.id, "prefab": p.prefab, "position": p.position})).collect::<Vec<_>>(),
                    "lines": text.lines().count(),
                }),
                Err(e) => json!({"map": id, "file": format!("game/assets/{rel}"), "error": e.to_string()}),
            });
        }
        let shots = named_shots(&assets.join(format!("data/capture/{id}.ron")));
        let marks = named_shots(&folder.join("viewer_cameras.ron"));
        if !shots.is_empty() || !marks.is_empty() {
            cameras.push(json!({"map": id, "capture_shots": shots, "viewer_bookmarks": marks,
                                "file": format!("game/assets/data/capture/{id}.ron")}));
        }
        maps.push(json!({
            "id": id,
            "registered": def.is_some(),
            "kind": if data_map { "data" } else if def.is_some() { "code" } else { "folder only" },
            "part_of": def.and_then(|d| d.base),
            "layer_files": files.iter().map(|f| f.strip_prefix(assets).unwrap_or(f).to_string_lossy().replace('\\', "/")).collect::<Vec<_>>(),
            "user_layer": folder.join(layer::USER_FILE).is_file(),
            "proposal": folder.join(layer::PROPOSAL_FILE).is_file(),
            "own_prefabs": map_dir(assets, &id).is_dir(),
            "capture_shots": shots.len(),
            "view": format!("node tools/dev.mjs view {id}"),
            "check": format!("node tools/dev.mjs check {id}"),
        }));
    }
    (Value::Array(maps), Value::Array(sectors), Value::Array(cameras))
}

/// The `name:` of every shot of a capture or bookmark file (read loosely: only the names).
fn named_shots(path: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let Ok(v) = ron::from_str::<ron::Value>(&text) else { return Vec::new() };
    let mut out = Vec::new();
    collect_names(&v, &mut out);
    out
}

fn collect_names(v: &ron::Value, out: &mut Vec<String>) {
    match v {
        ron::Value::Map(m) => {
            for (k, x) in m.iter() {
                if matches!(k, ron::Value::String(s) if s == "name")
                    && let ron::Value::String(s) = x
                {
                    out.push(s.clone());
                }
                collect_names(x, out);
            }
        }
        ron::Value::Seq(s) => s.iter().for_each(|x| collect_names(x, out)),
        ron::Value::Option(Some(x)) => collect_names(x, out),
        _ => {}
    }
}

/// Material ids: what bullets meet (`penetration.ron`), the paints and looks a blockout or building takes, the decal
/// textures and the material profiles (`data/materials/`).
fn material_index(assets: &Path) -> Value {
    let keys_of = |file: &str, field: &str| -> Vec<String> {
        let Ok(text) = std::fs::read_to_string(assets.join(file)) else { return Vec::new() };
        let Ok(ron::Value::Map(m)) = ron::from_str::<ron::Value>(&text) else { return Vec::new() };
        let Some((_, v)) = m.iter().find(|(k, _)| matches!(k, ron::Value::String(s) if s == field)) else {
            return Vec::new();
        };
        match v {
            ron::Value::Map(inner) => inner
                .iter()
                .filter_map(|(k, _)| if let ron::Value::String(s) = k { Some(s.clone()) } else { None })
                .collect(),
            ron::Value::Seq(items) => {
                let mut names = Vec::new();
                for it in items {
                    if let ron::Value::Map(f) = it {
                        for (k, x) in f.iter() {
                            if matches!(k, ron::Value::String(s) if s == "id" || s == "name")
                                && let ron::Value::String(s) = x
                            {
                                names.push(s.clone());
                            }
                        }
                    }
                }
                names
            }
            _ => Vec::new(),
        }
    };
    let mut profiles: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (folder, key) in [("data/materials", "materials"), ("data/lighting_profiles", "profiles")] {
        for e in std::fs::read_dir(assets.join(folder)).into_iter().flatten().flatten() {
            let p = e.path();
            if p.extension().is_some_and(|x| x == "ron") {
                profiles
                    .entry(key.into())
                    .or_default()
                    .push(format!("game/assets/{folder}/{}", p.file_name().unwrap_or_default().to_string_lossy()));
            }
        }
    }
    json!({
        "phys": keys_of("data/penetration.ron", "materials"),
        "decals": keys_of("decals/decals.ron", "decals"),
        "material_files": profiles.get("materials"),
        "lighting_profiles": profiles.get("profiles"),
        "note": "phys: what a kit part or clip is made of for bullets (a part's `phys`). Paint/look names: docs/dev/MATERIALS.md.",
    })
}

fn commands() -> Value {
    json!([
        {"what": "view a map (window, live reload)", "run": "node tools/dev.mjs view <map> [--sector s] [--camera c]"},
        {"what": "check a map (no GPU, no game build)", "run": "node tools/dev.mjs check <map>"},
        {"what": "pictures of a map", "run": "node tools/dev.mjs capture <map> [--shots a,b]"},
        {"what": "viewer pictures (all named cameras) then exit", "run": "node tools/dev.mjs view <map> --capture-all"},
        {"what": "rebuild these indexes", "run": "node tools/dev.mjs index"},
        {"what": "build the game (dev, with live reload)", "run": "node tools/dev.mjs build"},
        {"what": "optimized build that rebuilds fast", "run": "node tools/dev.mjs build --profile playtest"},
        {"what": "targeted tests", "run": "node tools/dev.mjs test <package> [filter]"},
        {"what": "build-time benchmark", "run": "node tools/dev.mjs bench --label <name>"},
        {"what": "kit pieces as JSON", "run": "cargo run -p vetf_maps --bin kit_check -- --catalog"},
    ])
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// A path from the output folder to `target` under the repo (both absolute), with `/`.
fn rel_from(out: &Path, repo: &Path, target: &str) -> String {
    let out = out.canonicalize().unwrap_or_else(|_| out.to_path_buf());
    let repo = repo.canonicalize().unwrap_or_else(|_| repo.to_path_buf());
    let up = out.strip_prefix(&repo).map(|r| r.components().count()).unwrap_or(0);
    format!("{}{}", "../".repeat(up), target)
}

fn catalog_html(
    kit: &Value,
    props: &Value,
    prefabs: &Value,
    maps: &Value,
    out: &Path,
    repo: &Path,
    _assets: &Path,
) -> String {
    let mut cards = String::new();
    let mut card = |kind: &str,
                    id: &str,
                    title: &str,
                    sub: &str,
                    size: &Value,
                    thumb: Option<&str>,
                    detail: &str,
                    place: &str| {
        let img = match thumb {
            Some(t) => format!("<img loading=lazy src=\"{}\" alt=\"\">", esc(&rel_from(out, repo, t))),
            None => "<div class=noimg>no picture</div>".into(),
        };
        let size_s = match size {
            Value::Array(a) => {
                a.iter().map(|v| format!("{:.2}", v.as_f64().unwrap_or(0.0))).collect::<Vec<_>>().join(" × ")
            }
            Value::Object(o) => o
                .get("default")
                .and_then(Value::as_array)
                .map(|a| a.iter().map(|v| format!("{:.2}", v.as_f64().unwrap_or(0.0))).collect::<Vec<_>>().join(" × "))
                .unwrap_or_default(),
            _ => String::new(),
        };
        let hay = format!("{kind} {id} {title} {sub} {detail}").to_lowercase();
        cards.push_str(&format!(
            "<div class=card data-kind=\"{kind}\" data-q=\"{}\">{img}<div class=t><b>{}</b> <span class=k>{kind}</span></div>\
             <div class=id>{}</div><div class=s>{}</div><div class=s>{}</div><details><summary>place</summary><code>{}</code><p>{}</p></details></div>\n",
            esc(&hay), esc(title), esc(id), esc(sub), esc(&if size_s.is_empty() { String::new() } else { format!("{size_s} m") }),
            esc(place), esc(detail)
        ));
    };
    for p in kit.as_array().into_iter().flatten() {
        let mats: Vec<String> = p["materials"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m["phys"].as_str().map(str::to_string))
            .collect();
        card(
            "kit",
            p["id"].as_str().unwrap_or(""),
            p["name"].as_str().unwrap_or(""),
            &format!("{} · {} tris · {}", p["group"].as_str().unwrap_or(""), p["budget_tris"], mats.join(", ")),
            &p["size_m"],
            p["thumbnail"].as_str(),
            p["about"].as_str().unwrap_or(""),
            p["place_as"].as_str().unwrap_or(""),
        );
    }
    for p in prefabs.as_array().into_iter().flatten() {
        card(
            "prefab",
            p["id"].as_str().unwrap_or(""),
            p["name"].as_str().unwrap_or(""),
            &format!("{} · {}", p["category"].as_str().unwrap_or(""), p["file"].as_str().unwrap_or("")),
            &p["size_m"],
            None,
            p["about"].as_str().unwrap_or(""),
            p["place_as"].as_str().unwrap_or(""),
        );
    }
    for p in props.as_array().into_iter().flatten() {
        let id = p["id"].as_str().unwrap_or("");
        card(
            "prop",
            id,
            id,
            &format!("{} · {}", p["category"].as_str().unwrap_or(""), p["collision"].as_str().unwrap_or("")),
            &p["size_m"],
            p["thumbnail"].as_str(),
            "",
            p["place_as"].as_str().unwrap_or(""),
        );
    }
    let map_rows: String = maps
        .as_array()
        .into_iter()
        .flatten()
        .map(|m| {
            format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td><code>{}</code></td></tr>",
                esc(m["id"].as_str().unwrap_or("")),
                esc(m["kind"].as_str().unwrap_or("")),
                m["layer_files"].as_array().map_or(0, Vec::len),
                m["capture_shots"],
                esc(m["view"].as_str().unwrap_or(""))
            )
        })
        .collect();
    format!(
        r#"<!DOCTYPE html><html lang=en><head><meta charset=utf-8><title>VAL ETF asset catalog</title>
<style>
body{{font:14px/1.4 system-ui,sans-serif;margin:0;background:#16181c;color:#e6e6e6}}
header{{position:sticky;top:0;background:#1f2228;padding:10px 16px;display:flex;gap:12px;align-items:center;z-index:2;border-bottom:1px solid #333}}
input{{flex:1;padding:8px;border-radius:6px;border:1px solid #444;background:#111;color:#eee;font-size:15px}}
button{{padding:6px 10px;border-radius:6px;border:1px solid #444;background:#2a2e36;color:#ddd;cursor:pointer}}
button.on{{background:#3d6bd1;color:#fff}}
main{{display:grid;grid-template-columns:repeat(auto-fill,minmax(220px,1fr));gap:10px;padding:16px}}
.card{{background:#1f2228;border:1px solid #2e323a;border-radius:8px;padding:8px;overflow:hidden}}
.card img,.noimg{{width:100%;aspect-ratio:4/3;object-fit:contain;background:#0d0e10;border-radius:4px}}
.noimg{{display:flex;align-items:center;justify-content:center;color:#666;font-size:12px}}
.t{{margin-top:6px}} .k{{font-size:11px;color:#9ab;border:1px solid #456;border-radius:4px;padding:0 4px}}
.id{{font-family:ui-monospace,monospace;color:#8fc;font-size:12px}} .s{{color:#aaa;font-size:12px}}
code{{font-size:11px;word-break:break-all;color:#fc9}} details p{{color:#bbb;font-size:12px}}
table{{border-collapse:collapse;margin:0 16px 24px}} td,th{{border-bottom:1px solid #333;padding:4px 10px;text-align:left}}
h2{{margin:16px}}
</style></head><body>
<header><input id=q placeholder="search: id, name, group, material, tag…" autofocus>
<button data-k=all class=on>all</button><button data-k=kit>kit</button><button data-k=prefab>prefabs</button><button data-k=prop>props</button>
<span id=n></span></header>
<main id=grid>
{cards}</main>
<h2>Maps</h2><table><tr><th>id</th><th>kind</th><th>layer files</th><th>shots</th><th>view</th></tr>{map_rows}</table>
<script>
const q=document.getElementById('q'),cards=[...document.querySelectorAll('.card')],n=document.getElementById('n');let kind='all';
function f(){{const w=q.value.toLowerCase().split(/\s+/).filter(Boolean);let c=0;for(const e of cards){{const ok=(kind==='all'||e.dataset.kind===kind)&&w.every(x=>e.dataset.q.includes(x));e.style.display=ok?'':'none';c+=ok}}n.textContent=c+' shown'}}
q.oninput=f;for(const b of document.querySelectorAll('button'))b.onclick=()=>{{kind=b.dataset.k;document.querySelectorAll('button').forEach(x=>x.classList.toggle('on',x===b));f()}};f();
</script></body></html>
"#
    )
}
