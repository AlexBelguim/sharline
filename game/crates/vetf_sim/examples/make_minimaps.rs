//! Draws every map's minimap from the maps' own data (collision, terrain, layout), never by hand, and the HUD's
//! minimap marker icons:
//!
//! - `game/assets/maps/<map>/minimap.png` and its bounds file `minimap.ron` (`vetf_sim::minimap::MinimapBounds`);
//!   the Showhome v3 variants share `maps/showhome_v3/` (`minimap` and `minimap_full`);
//! - `game/assets/ui/minimap/*.png`: the arrow, dot, ring, extract, spawn and bounty icons (white, tinted in game).
//!
//! The look is `game/assets/data/minimap.ron` `style`. Run it after a map or the style changes:
//!
//! ```text
//! cd game && cargo run -p vetf_sim --example make_minimaps --release            # every map and the icons
//! cd game && cargo run -p vetf_sim --example make_minimaps --release -- extraction range   # just these
//! ```
//!
//! A new map: add it to [`MAPS`] (its pixels per metre and border) with a recipe in [`draw`] if it needs more than
//! its brushes (a terrain, place names); a map `vetf_sim::maps::by_name` builds is drawn from its brushes as it is.
//!
//! The extraction map's points of interest and tracks come from its design layout
//! (`design/maps/extraction/data/extraction_layout.json`); without it the map is drawn without them.

use glam::Vec2;
use std::fs;
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;
use vetf_sim::maps;
use vetf_sim::minimap::raster::{Ground, Path as Track, Picture, Style};
use vetf_sim::minimap::source::{self, Generated, around, design_point, design_rect};
use vetf_sim::minimap::{MinimapData, Poi, PoiKind};

const GENERATOR: &str = "cd game && cargo run -p vetf_sim --example make_minimaps --release";
/// No image side passes this (any GPU takes it).
const MAX_PX: u32 = 4096;

/// Every map the host can pick (`val_etf` `menu/host.rs` `MAPS`), with its pixels per metre and border.
const MAPS: [(&str, f32, f32); 7] = [
    ("showhome", 6.0, 8.0),
    ("showhome_v3", 6.0, 24.0),
    ("showhome_full", 4.0, 20.0),
    ("extraction", 1.5, 40.0),
    ("range", 4.0, 10.0),
    ("fjord_range", 3.0, 10.0),
    ("harbour_yard", 6.0, 10.0),
];

fn main() -> ExitCode {
    let only: Vec<String> = std::env::args().skip(1).map(|a| a.to_ascii_lowercase()).collect();
    let game = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let assets = game.join("assets");
    let data = match fs::read_to_string(assets.join("data/minimap.ron")).map(|t| MinimapData::parse(&t)) {
        Ok(Ok(d)) => d,
        Ok(Err(e)) => {
            eprintln!("game/assets/data/minimap.ron: {e}");
            return ExitCode::FAILURE;
        }
        Err(e) => {
            eprintln!("game/assets/data/minimap.ron: {e}");
            return ExitCode::FAILURE;
        }
    };
    let layout = fs::read(game.join("../design/maps/extraction/data/extraction_layout.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok());
    if layout.is_none() {
        eprintln!("note: no design/maps/extraction/data/extraction_layout.json: no extraction place names or tracks");
    }
    let mut failed = false;
    // Every map above, or the ones named; a name not above is drawn like a brush map (4 px/m, a 10 m border).
    let mut jobs: Vec<(String, f32, f32)> = MAPS
        .iter()
        .filter(|(id, ..)| only.is_empty() || only.iter().any(|o| o == id))
        .map(|&(id, ppm, border)| (id.to_string(), ppm, border))
        .collect();
    for o in only.iter().filter(|o| *o != "icons" && !MAPS.iter().any(|(id, ..)| id == o)) {
        jobs.push((o.clone(), 4.0, 10.0));
    }
    for (id, ppm, border) in jobs {
        let id = id.as_str();
        let t = Instant::now();
        match draw(id, ppm, border, &assets, &data.style, layout.as_ref()) {
            Ok(g) => match write(&assets, &g) {
                Ok(png) => println!(
                    "{id}: {} x {} px ({:.2} px/m), {} places, {:.1} s -> {}",
                    g.bounds.size[0],
                    g.bounds.size[1],
                    g.bounds.px_per_m(),
                    g.bounds.pois.len(),
                    t.elapsed().as_secs_f32(),
                    png.display()
                ),
                Err(e) => {
                    eprintln!("{id}: {e}");
                    failed = true;
                }
            },
            Err(e) => {
                eprintln!("{id}: {e}");
                failed = true;
            }
        }
    }
    if only.is_empty() || only.iter().any(|o| o == "icons") {
        match icons(&assets.join("ui/minimap")) {
            Ok(n) => println!("icons: {n} -> game/assets/ui/minimap/"),
            Err(e) => {
                eprintln!("icons: {e}");
                failed = true;
            }
        }
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

fn draw(
    id: &str,
    ppm: f32,
    border: f32,
    assets: &Path,
    style: &Style,
    layout: Option<&serde_json::Value>,
) -> Result<Generated, String> {
    let err = |e: vetf_sim::build_mode::BuildError| e.to_string();
    Ok(match id {
        "showhome" => {
            let level = maps::showhome();
            let scene = source::level_scene(&level, None, vec![]);
            source::generate(id, &scene, style, around(scene.playable, border), ppm, MAX_PX, GENERATOR)
        }
        "range" | "fjord_range" => {
            let (level, areas) = if id == "range" {
                (maps::range(), maps::range::range_areas())
            } else {
                (maps::fjord_range(), maps::fjord_range::fjord_areas())
            };
            let pois = areas
                .into_iter()
                .map(|(name, at)| Poi {
                    id: name.replace(' ', "_"),
                    name: name.into(),
                    kind: PoiKind::Practice,
                    at: [at.x, at.z],
                })
                .collect();
            let scene = source::level_scene(&level, None, pois);
            source::generate(id, &scene, style, around(scene.playable, border), ppm, MAX_PX, GENERATOR)
        }
        "showhome_v3" | "showhome_full" => {
            let preview = maps::showhome_v3::load_with_placements(assets, id, None).map_err(err)?;
            let origin = [preview.origin[0], preview.origin[1]];
            let playable = design_rect(preview.play_bounds_design, origin);
            // ShowhomeFull is the extraction map's Showhome and Worksite: their names from its layout.
            let pois = if id == "showhome_full" {
                layout_pois(layout, origin).into_iter().filter(|p| p.id == "SHOWHOME" || p.id == "WORKSITE").collect()
            } else {
                vec![]
            };
            let scene = source::level_scene(&preview.level, Some(playable), pois);
            source::generate(id, &scene, style, around(playable, border), ppm, MAX_PX, GENERATOR)
        }
        "extraction" => {
            let map = maps::extraction::load(assets).map_err(err)?;
            let scene = source::extraction_scene(&map, layout_tracks(layout), layout_pois(layout, [0.0, 0.0]));
            source::generate(id, &scene, style, around(scene.playable, border), ppm, MAX_PX, GENERATOR)
        }
        // any other map the simulation builds by name: its brushes, everything it draws
        _ => {
            let level = maps::by_name(id).ok_or_else(|| format!("no map {id} (vetf_sim::maps::by_name)"))?;
            let scene = source::level_scene(&level, None, vec![]);
            source::generate(id, &scene, style, around(scene.playable, border), ppm, MAX_PX, GENERATOR)
        }
    })
}

/// The extraction layout's points of interest (hot zones, places, small spots), in Bevy (x, z) after `origin`.
fn layout_pois(layout: Option<&serde_json::Value>, origin: [f64; 2]) -> Vec<Poi> {
    let Some(pois) = layout.and_then(|l| l["pois"].as_array()) else { return vec![] };
    pois.iter()
        .filter_map(|p| {
            let node = p["node"].as_array()?;
            let (x, y) = (node.first()?.as_f64()?, node.get(1)?.as_f64()?);
            let kind = match p["kind"].as_str().unwrap_or("") {
                "hot" => PoiKind::Hot,
                "micro" => PoiKind::Minor,
                _ => PoiKind::Place,
            };
            let name = p["label"].as_str().or(p["name"].as_str())?.to_string();
            Some(Poi { id: p["id"].as_str()?.to_string(), name, kind, at: design_point(x, y, origin) })
        })
        .collect()
}

/// The extraction layout's roads as tracks painted on the ground (the main roads are in the land cover already;
/// this keeps the gravel lanes and site tracks visible).
fn layout_tracks(layout: Option<&serde_json::Value>) -> Vec<Track> {
    let Some(roads) = layout.and_then(|l| l["roads"].as_array()) else { return vec![] };
    roads
        .iter()
        .filter_map(|r| {
            let (width_m, ground) = match r["kind"].as_str()? {
                "main" => (9.0, Ground::Asphalt),
                "street" => (6.5, Ground::Asphalt),
                _ => (3.5, Ground::Gravel),
            };
            let points = r["pts"]
                .as_array()?
                .iter()
                .filter_map(|p| {
                    let p = p.as_array()?;
                    let [x, y] = design_point(p.first()?.as_f64()?, p.get(1)?.as_f64()?, [0.0, 0.0]);
                    Some(Vec2::new(x, y))
                })
                .collect::<Vec<_>>();
            (points.len() >= 2).then_some(Track { points, width_m, ground })
        })
        .collect()
}

/// Writes the picture and its bounds file; returns the picture's path.
fn write(assets: &Path, g: &Generated) -> Result<PathBuf, String> {
    let (ron_path, png_path) = vetf_sim::minimap::paths_for(&g.bounds.map_id);
    let (ron_path, png_path) = (assets.join(ron_path), assets.join(png_path));
    if let Some(dir) = png_path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    write_png(&png_path, &g.picture)?;
    fs::write(&ron_path, g.bounds.to_ron()).map_err(|e| format!("{}: {e}", ron_path.display()))?;
    Ok(png_path)
}

fn write_png(path: &Path, pic: &Picture) -> Result<(), String> {
    let file = fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut enc = png::Encoder::new(BufWriter::new(file), pic.width, pic.height);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::High);
    let mut w = enc.write_header().map_err(|e| format!("{}: {e}", path.display()))?;
    w.write_image_data(&pic.rgba).map_err(|e| format!("{}: {e}", path.display()))?;
    w.finish().map_err(|e| format!("{}: {e}", path.display()))
}

// ---------------------------------------------------------------------------------------------- icons

/// Icon size (px); the HUD scales them down, so they stay sharp at any HUD scale.
const ICON: u32 = 64;
/// The dark edge every filled icon has, so a tinted icon reads on any ground (px).
const EDGE: f32 = 3.0;

/// Signed distance from `p` to a convex or concave polygon (negative inside).
fn sd_polygon(p: Vec2, v: &[Vec2]) -> f32 {
    let mut d = (p - v[0]).length_squared();
    let mut s = 1.0;
    let mut j = v.len() - 1;
    for i in 0..v.len() {
        let e = v[j] - v[i];
        let w = p - v[i];
        let b = w - e * (w.dot(e) / e.length_squared()).clamp(0.0, 1.0);
        d = d.min(b.length_squared());
        let c = [p.y >= v[i].y, p.y < v[j].y, e.x * w.y > e.y * w.x];
        if c.iter().all(|x| *x) || c.iter().all(|x| !*x) {
            s = -s;
        }
        j = i;
    }
    s * d.sqrt()
}

/// Draws an icon from a signed distance function (px, centre at the icon's middle, y down): white inside, a
/// dark `EDGE` px rim around it when `edge`, then `cut` (a second distance) knocked out in dark.
fn icon(sd: impl Fn(Vec2) -> f32, cut: Option<&dyn Fn(Vec2) -> f32>, edge: bool) -> Picture {
    let mut rgba = vec![0u8; (ICON * ICON * 4) as usize];
    let c = Vec2::splat(ICON as f32 / 2.0);
    for y in 0..ICON {
        for x in 0..ICON {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - c;
            let d = sd(p);
            let inside = (0.5 - d).clamp(0.0, 1.0);
            let rim = if edge { (0.5 - (d - EDGE)).clamp(0.0, 1.0) } else { inside };
            // white over dark: the white's share of the covered area
            let mut white = inside;
            if let Some(cut) = cut {
                white *= (cut(p) + 0.5).clamp(0.0, 1.0);
            }
            let alpha = rim.max(inside);
            let v = if alpha > 0.0 { white / alpha } else { 0.0 };
            let lum = 0.02 + 0.98 * v;
            let i = ((y * ICON + x) * 4) as usize;
            let b = (lum * 255.0).round() as u8;
            rgba[i..i + 4].copy_from_slice(&[b, b, b, (alpha * 255.0).round() as u8]);
        }
    }
    Picture { width: ICON, height: ICON, rgba }
}

fn icons(dir: &Path) -> Result<usize, String> {
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let poly = |pts: &[(f32, f32)]| pts.iter().map(|&(x, y)| Vec2::new(x, y)).collect::<Vec<_>>();
    // The arrow: a dart pointing up, its notch at the back (you and your teammates).
    let dart = poly(&[(0.0, -26.0), (20.0, 22.0), (0.0, 11.0), (-20.0, 22.0)]);
    // An exit arrow (up) knocked out of the extract's diamond.
    let exit = poly(&[(0.0, -13.0), (10.0, -2.0), (4.0, -2.0), (4.0, 11.0), (-4.0, 11.0), (-4.0, -2.0), (-10.0, -2.0)]);
    let hex: Vec<Vec2> = (0..6)
        .map(|k| {
            let a = std::f32::consts::FRAC_PI_3 * k as f32 + std::f32::consts::FRAC_PI_6;
            Vec2::new(a.cos(), a.sin()) * 25.0
        })
        .collect();
    let set: Vec<(&str, Picture)> = vec![
        ("arrow", icon(|p| sd_polygon(p, &dart), None, true)),
        ("dot", icon(|p| p.length() - 20.0, None, true)),
        // The ping's ring: no dark edge (it grows over the map).
        ("ring", icon(|p| (p.length() - 27.0).abs() - 2.5, None, false)),
        (
            "extract",
            icon(
                |p| (p.x.abs() + p.y.abs()) * std::f32::consts::FRAC_1_SQRT_2 - 19.0,
                Some(&|p: Vec2| sd_polygon(p, &exit)),
                true,
            ),
        ),
        // A spawn area: a hexagon outline.
        ("spawn", icon(|p| sd_polygon(p, &hex).abs() - 3.5, None, true)),
        // A bounty: a ring around a dot.
        ("bounty", icon(|p| ((p.length() - 21.0).abs() - 3.5).min(p.length() - 8.0), None, true)),
        // Your view: a soft 90 degree wedge up from the centre (no edge; its alpha falls off with distance).
        ("cone", cone()),
    ];
    for (name, pic) in &set {
        write_png(&dir.join(format!("{name}.png")), pic)?;
    }
    Ok(set.len())
}

/// The view cone: white, 90 degrees wide, pointing up from the image's centre, fading out toward the edge.
fn cone() -> Picture {
    let n = ICON * 2;
    let mut rgba = vec![0u8; (n * n * 4) as usize];
    let c = Vec2::splat(n as f32 / 2.0);
    for y in 0..n {
        for x in 0..n {
            let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) - c;
            let r = p.length();
            // the angle from straight up
            let a = p.x.atan2(-p.y).abs();
            let side = ((std::f32::consts::FRAC_PI_4 - a) * r + 0.5).clamp(0.0, 1.0);
            let fade = (1.0 - r / (n as f32 / 2.0)).clamp(0.0, 1.0);
            let alpha = side * fade * fade;
            let i = ((y * n + x) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&[255, 255, 255, (alpha * 255.0).round() as u8]);
        }
    }
    Picture { width: n, height: n, rgba }
}
