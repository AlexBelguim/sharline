//! The current level as a resource, and where the game's asset folder is (`val_etf`'s `config.rs` re-exports both).

use bevy::prelude::*;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use vetf_sim::level::Level;

/// The level being played (host picks it; clients load it by name from the match state).
#[derive(Resource, Clone, Deref)]
pub struct CurrentLevel(pub Arc<Level>);

/// The game's asset folder (`game/assets`), found once at start-up; every file the game reads at run time
/// (textures, images, data) comes from here. See [`pick_assets_root`] for the search order.
pub fn assets_root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
        let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let env = std::env::var_os("VETF_ASSETS").filter(|v| !v.is_empty()).map(PathBuf::from);
        let root = pick_assets_root(env.clone(), exe_dir.as_deref(), &source);
        // Before logging starts (the asset plugin needs the folder first), so on stderr.
        if let Some(env) = env.filter(|e| std::path::absolute(e).ok().as_deref() != Some(root.as_path())) {
            eprintln!("VETF_ASSETS={} has no data/rules.ron; using {}", env.display(), root.display());
        }
        root
    })
}

/// Where the asset folder is, in this order: `VETF_ASSETS` if set; an `assets` folder next to the exe (a
/// copied build) or in the nearest folder above it (`target/debug`, `target/release` and
/// `target/<triple>/release` all sit under `game/`); else the source tree the binary was built from. Only a
/// folder with `data/rules.ron` counts, so the repository's art `assets/` folder never matches.
///
/// The result is absolute: Bevy joins a relative asset path to the exe's folder (or `CARGO_MANIFEST_DIR`),
/// not to the current directory the data files were checked against (a relative `VETF_ASSETS`).
pub fn pick_assets_root(env: Option<PathBuf>, exe_dir: Option<&Path>, source: &Path) -> PathBuf {
    let is_root = |d: &Path| d.join("data").join("rules.ron").is_file();
    let mut candidates: Vec<PathBuf> = env.into_iter().collect();
    if let Some(dir) = exe_dir {
        candidates.extend(dir.ancestors().map(|a| a.join("assets")));
    }
    candidates.push(source.to_path_buf());
    let root = candidates.into_iter().find(|d| is_root(d)).unwrap_or_else(|| source.to_path_buf());
    // `absolute` (not `canonicalize`): no verbatim prefix on Windows, which would break `ui/icons/x.png`.
    std::path::absolute(&root).unwrap_or(root)
}
