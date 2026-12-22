//! Pictures of the menus, for looking at a screen without playing: `val_etf --ui-sheet <folder>` starts the game hidden,
//! silent and on its own settings (as capture mode does), puts each [`PAGES`] screen up in turn and saves it as a PNG.

use crate::config::{self, Cli};
use crate::menu::sheet::PAGES;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use bevy::window::{PresentMode, WindowResolution};
use std::path::PathBuf;

const SIZE: (u32, u32) = (1920, 1080);
/// How long a page gets to load its pictures and settle (the first one longer: fonts, shaders).
const FIRST_S: f32 = 6.0;
const SETTLE_S: f32 = 1.5;

pub fn requested(args: &[String]) -> bool {
    args.first().is_some_and(|a| a == "--ui-sheet")
}

#[derive(Resource)]
struct Sheet {
    out: PathBuf,
    target: Handle<Image>,
    page: usize,
    since: f32,
    shown: bool,
    asked: bool,
}

#[derive(Resource, Default)]
struct Saved(usize);

pub fn main(args: &[String]) -> AppExit {
    crate::capture::isolate();
    let Some(out) = args.get(1).map(PathBuf::from) else {
        eprintln!("ui sheet: --ui-sheet <folder>");
        return AppExit::from_code(2);
    };
    let mut data = config::load_game_data();
    crate::showcase::Showcase::load().apply_frames(&mut data);
    crate::big_stack_task_pools(None);
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(crate::render::executor::task_pools(None))
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "SHARD/LINE ui sheet".into(),
                    resolution: WindowResolution::new(SIZE.0, SIZE.1).with_scale_factor_override(1.0),
                    present_mode: PresentMode::AutoNoVsync,
                    visible: false,
                    focused: false,
                    skip_taskbar: true,
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin { file_path: config::assets_root().to_string_lossy().into_owned(), ..default() }),
    );
    let cli = Cli { width: SIZE.0, height: SIZE.1, name: "Player".into(), name_given: true, ..Cli::default() };
    crate::add_game(&mut app, cli, data);
    app.init_resource::<Saved>()
        .insert_resource(Sheet { out, target: Handle::default(), page: 0, since: 0.0, shown: false, asked: false })
        .add_systems(Startup, target)
        .add_systems(Update, step);
    app.run()
}

/// The UI draws into a picture: the window is hidden.
fn target(mut commands: Commands, mut images: ResMut<Assets<Image>>, mut sheet: ResMut<Sheet>) {
    let image = Image::new_target_texture(SIZE.0, SIZE.1, TextureFormat::Rgba8UnormSrgb, None);
    sheet.target = images.add(image);
    commands.spawn((
        Camera2d,
        Camera { order: 100, clear_color: ClearColorConfig::Custom(Color::BLACK), ..default() },
        RenderTarget::Image(sheet.target.clone().into()),
        IsDefaultUiCamera,
    ));
}

fn step(world: &mut World) {
    let now = world.resource::<Time<Real>>().elapsed_secs();
    let (page, since, shown, asked) = {
        let s = world.resource::<Sheet>();
        (s.page, s.since, s.shown, s.asked)
    };
    let Some((name, put_up)) = PAGES.get(page) else {
        world.write_message(AppExit::Success);
        return;
    };
    if !shown {
        put_up(world);
        let mut s = world.resource_mut::<Sheet>();
        (s.shown, s.since) = (true, now);
    } else if !asked && now - since > if page == 0 { FIRST_S } else { SETTLE_S } {
        let (path, target) = {
            let mut s = world.resource_mut::<Sheet>();
            s.asked = true;
            (s.out.join(format!("{name}.png")), s.target.clone())
        };
        world.spawn(Screenshot::image(target)).observe(move |ev: On<ScreenshotCaptured>, mut saved: ResMut<Saved>| {
            match crate::capture::run::save_png(&ev.image, &path) {
                Ok(note) => info!("ui sheet: {} {}", path.display(), note.unwrap_or_default()),
                Err(e) => error!("ui sheet: {e}"),
            }
            saved.0 += 1;
        });
    } else if asked && world.resource::<Saved>().0 > page {
        let mut s = world.resource_mut::<Sheet>();
        (s.page, s.shown, s.asked) = (page + 1, false, false);
    }
}
