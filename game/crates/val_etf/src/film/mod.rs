//! Films over the main menu: the intro, "Good morning" (DESIGN_DELTAS 124).
//!
//! [`PlayFilm`] starts one and exactly one [`FilmEnded`] answers it, whatever happens: played to the end, skipped (SPACE
//! held), or failed (no such film, a missing or broken file, or not in the main menu). While it plays it covers the whole
//! screen, every other sound is silent ([`SoundMix::hushed`]) and nothing under it gets a key or a click ([`input`]).
//!
//! A worker thread decodes the picture a few frames ahead ([`reel`]); its three planes go to the GPU as they are and
//! `film.wgsl` turns them into colour. The sound is an ordinary sound file, and its position is the film's clock.
//! Numbers and files: `game/assets/data/film.ron`.

mod av1;
mod input;
mod reel;
#[cfg(test)]
mod tests;

use crate::AppState;
use crate::settings::Settings;
use crate::sound::{SoundMix, master_gain};
use crate::ui_kit::*;
use bevy::asset::{LoadState, RenderAssetUsages};
use bevy::audio::{AudioPlayer, AudioSink, AudioSinkPlayback, AudioSource, PlaybackSettings, Volume};
use bevy::image::ImageSampler;
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use bevy::ui::FocusPolicy;
use bevy::window::PrimaryWindow;
use input::FilmInput;
use reel::{Next, Reel};
use serde::Deserialize;

/// Start a film. While one plays, another start is ignored.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct PlayFilm {
    pub id: String,
}

/// The answer to a [`PlayFilm`]: the film is off the screen.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub struct FilmEnded {
    pub id: String,
    pub how: Ending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    Played,
    Skipped,
    /// It could not be shown, or broke off.
    Failed,
}

const EMBEDDED: &str = include_str!("../../../../assets/data/film.ron");

/// Over everything, the loading screen (900) too.
const FILM_Z: i32 = 1000;

/// A sound that stands still this long (s) has stopped.
const STALLED_S: f32 = 0.5;

/// `game/assets/data/film.ron`.
#[derive(Resource, Debug, Clone, PartialEq, Deserialize)]
pub struct FilmData {
    films: Vec<FilmFiles>,
    hold_s: f32,
    hint_s: f32,
    grain: f32,
    grain_hz: f32,
    threads: u32,
    ahead: usize,
    sound_wait_s: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
struct FilmFiles {
    id: String,
    /// Both under the asset folder.
    picture: String,
    sound: String,
}

impl FilmData {
    fn embedded() -> FilmData {
        ron::from_str(EMBEDDED).expect("game/assets/data/film.ron is valid")
    }

    /// From the data folder (tunable without a rebuild), else the built-in copy.
    fn load() -> FilmData {
        let path = crate::config::assets_root().join("data").join("film.ron");
        match std::fs::read_to_string(&path).map(|text| ron::from_str(&text)) {
            Ok(Ok(d)) => d,
            Ok(Err(e)) => {
                error!("{} is invalid ({e}); using the built-in copy", path.display());
                Self::embedded()
            }
            Err(_) => Self::embedded(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
struct FilmUniform {
    /// x: the picture's width / height; y: grain; z: the grain's seed; w: 1 once there is a picture.
    a: Vec4,
}

/// The picture (`film.wgsl`).
#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
struct FilmMaterial {
    #[uniform(0)]
    u: FilmUniform,
    #[texture(1)]
    #[sampler(2)]
    y: Handle<Image>,
    #[texture(3)]
    cb: Handle<Image>,
    #[texture(4)]
    cr: Handle<Image>,
}

impl UiMaterial for FilmMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/film.wgsl".into()
    }
}

pub struct FilmPlugin;

impl Plugin for FilmPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(UiMaterialPlugin::<FilmMaterial>::default())
            .insert_resource(FilmData::load())
            .add_message::<PlayFilm>()
            .add_message::<FilmEnded>()
            .add_systems(Update, (start, run.run_if(resource_exists::<Showing>)).chain());
        input::plugin(app);
    }
}

/// The film on the screen.
#[derive(Resource)]
pub struct Showing {
    id: String,
    reel: Reel,
    material: Handle<FilmMaterial>,
    root: Entity,
    sound: Handle<AudioSource>,
    /// The sound playing, once the film runs.
    voice: Option<Entity>,
    /// The position it told last (s), and how long it has told the same one (s).
    told: f64,
    stalled: f32,
    /// Seconds since the start was asked for.
    waited: f32,
    /// Where the film is (s); None until its first picture and its sound are there.
    at: Option<f64>,
    /// How long the skip key has been held (s), and how long the hint still shows (s).
    held: f32,
    hint: f32,
}

#[derive(Component)]
struct Hint;

#[derive(Component)]
struct HintFill;

/// Where the film is after `dt` more: its own clock, drawn to the sound's position. A small difference (the sound card
/// reports in steps) is closed gently, a large one at once.
fn clock(at: f64, dt: f64, sound: Option<f64>) -> f64 {
    let at = at + dt;
    match sound {
        Some(s) if (s - at).abs() > 0.1 => s,
        Some(s) => at + (s - at) * 0.1,
        None => at,
    }
}

fn plane() -> Image {
    let mut image = Image::new_fill(
        Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[128],
        TextureFormat::R8Unorm,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::linear();
    image
}

fn start(
    mut asked: MessageReader<PlayFilm>,
    mut ended: MessageWriter<FilmEnded>,
    data: Res<FilmData>,
    state: Res<State<AppState>>,
    showing: Option<Res<Showing>>,
    fonts: Option<Res<UiFonts>>,
    server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<FilmMaterial>>,
    mut mix: ResMut<SoundMix>,
    mut keys: ResMut<FilmInput>,
    mut focus: ResMut<InputFocus>,
    mut commands: Commands,
) {
    let mut busy = showing.is_some();
    for PlayFilm { id } in asked.read() {
        if busy {
            warn!("film \"{id}\": another one is playing");
            continue;
        }
        let film = data.films.iter().find(|f| f.id == *id);
        let (Some(film), Some(fonts), AppState::MainMenu) = (film, fonts.as_ref(), state.get()) else {
            warn!("film \"{id}\": no such film, or not in the main menu");
            ended.write(FilmEnded { id: id.clone(), how: Ending::Failed });
            continue;
        };
        let material = materials.add(FilmMaterial {
            u: FilmUniform::default(),
            y: images.add(plane()),
            cb: images.add(plane()),
            cr: images.add(plane()),
        });
        let root = commands
            .spawn((
                Name::new("film"),
                GlobalZIndex(FILM_Z),
                Interaction::None,
                FocusPolicy::Block,
                Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() },
                BackgroundColor(Color::BLACK),
                MaterialNode(material.clone()),
            ))
            .with_children(|c| {
                c.spawn((
                    Hint,
                    Visibility::Hidden,
                    BackgroundColor(hexa_exact(0x1B1B2F, 0.95)),
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(8),
                        padding: UiRect::axes(px(20), px(12)),
                        ..abs(None, Some(48.0), None, Some(44.0))
                    },
                ))
                .with_children(|h| {
                    h.spawn(fonts.text("HOLD SPACE TO SKIP", Face::Display, 700, 20.0, TEXT_HI, 0.08));
                    h.spawn((Node { width: percent(100), height: px(3), ..default() }, BackgroundColor(white(0.2))))
                        .with_children(|b| {
                            b.spawn((
                                HintFill,
                                Node { width: percent(0), height: percent(100), ..default() },
                                BackgroundColor(TEXT_HI),
                            ));
                        });
                });
            })
            .id();
        commands.insert_resource(Showing {
            id: id.clone(),
            reel: Reel::open(crate::config::assets_root().join(&film.picture), data.threads as i32, data.ahead),
            material,
            root,
            sound: server.load(&film.sound),
            voice: None,
            told: 0.0,
            stalled: 0.0,
            waited: 0.0,
            at: None,
            held: 0.0,
            hint: data.hint_s,
        });
        mix.hushed = true;
        keys.begin();
        focus.clear();
        busy = true;
    }
}

fn run(
    time: Res<Time<Real>>,
    data: Res<FilmData>,
    state: Res<State<AppState>>,
    settings: Res<Settings>,
    server: Res<AssetServer>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut film: ResMut<Showing>,
    mut keys: ResMut<FilmInput>,
    mut mix: ResMut<SoundMix>,
    mut sinks: Query<&mut AudioSink>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<FilmMaterial>>,
    mut hints: Query<&mut Visibility, With<Hint>>,
    mut fills: Query<&mut Node, With<HintFill>>,
    mut ended: MessageWriter<FilmEnded>,
    mut commands: Commands,
) {
    let film = &mut *film;
    let dt = time.delta_secs();
    film.waited += dt;

    // Skipping: the hint on any key, the skip itself on one held.
    film.hint = if keys.take_pressed() { data.hint_s } else { (film.hint - dt).max(0.0) };
    film.held = if keys.skip_held() { film.held + dt } else { 0.0 };
    for mut v in &mut hints {
        v.set_if_neq(if film.hint > 0.0 || film.held > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
    for mut n in &mut fills {
        n.width = percent((film.held / data.hold_s).min(1.0) * 100.0);
    }

    // The film starts once its first picture and its sound are there (or the sound is not coming).
    if film.at.is_none() && film.reel.ready() {
        let sound = match server.load_state(&film.sound) {
            LoadState::Loaded => Some(true),
            LoadState::Failed(e) => {
                warn!("film \"{}\": no sound ({e})", film.id);
                Some(false)
            }
            _ => (film.waited > data.sound_wait_s).then_some(false),
        };
        if let Some(heard) = sound {
            film.at = Some(0.0);
            if heard {
                let settings = PlaybackSettings { volume: Volume::SILENT, muted: mix.muted, ..PlaybackSettings::ONCE };
                film.voice = Some(commands.spawn((AudioPlayer(film.sound.clone()), settings)).id());
            }
        }
    } else if let Some(at) = film.at {
        let sink = film.voice.and_then(|v| sinks.get_mut(v).ok());
        let heard = sink.and_then(|mut sink| {
            let focused = mix.ignore_focus || windows.iter().next().is_none_or(|w| w.focused);
            sink.set_volume(Volume::Linear(master_gain(&settings.audio, focused)));
            let now = sink.position().as_secs_f64();
            (film.told, film.stalled) = if now == film.told { (now, film.stalled + dt) } else { (now, 0.0) };
            // (A finished sound, or one whose device went away, does not tell the time any more.)
            (!sink.empty() && film.stalled < STALLED_S).then_some(now)
        });
        film.at = Some(clock(at, dt as f64, heard));
    }

    let mut how = None;
    if let Some(at) = film.at {
        match film.reel.at(at) {
            Next::Picture(p) => {
                if let Some(mut m) = materials.get_mut(&film.material) {
                    m.u.a.x = p.width as f32 / p.height as f32;
                    m.u.a.w = 1.0;
                    let (cw, ch) = (p.width.div_ceil(2), p.height.div_ceil(2));
                    for (h, bytes, w, h2) in
                        [(&m.y, p.y, p.width, p.height), (&m.cb, p.u, cw, ch), (&m.cr, p.v, cw, ch)]
                    {
                        if let Some(mut image) = images.get_mut(h) {
                            image.texture_descriptor.size = Extent3d { width: w, height: h2, depth_or_array_layers: 1 };
                            image.data = Some(bytes);
                        }
                    }
                }
            }
            Next::Same => {}
            Next::End => how = Some(Ending::Played),
        }
        if let Some(mut m) = materials.get_mut(&film.material) {
            m.u.a.y = data.grain;
            m.u.a.z = (at * data.grain_hz as f64).floor() as f32 % 97.0;
        }
    }
    if let Some(e) = film.reel.broken() {
        warn!("film \"{}\": {e}", film.id);
        how = Some(Ending::Failed);
    }
    if film.held >= data.hold_s || *state.get() != AppState::MainMenu {
        how = Some(Ending::Skipped);
    }
    let Some(how) = how else { return };
    info!("film \"{}\": {how:?}", film.id);
    commands.entity(film.root).try_despawn();
    if let Some(v) = film.voice {
        commands.entity(v).try_despawn();
    }
    commands.remove_resource::<Showing>();
    mix.hushed = false;
    keys.end();
    ended.write(FilmEnded { id: film.id.clone(), how });
}

/// For `--ui-sheet`: the intro, a moment in.
pub(crate) fn sheet(world: &mut World) {
    world.write_message(PlayFilm { id: "good_morning".into() });
}

/// The same film further on, with the skip hint.
pub(crate) fn sheet_skip(world: &mut World) {
    if let Some(mut film) = world.get_resource_mut::<Showing>() {
        (film.at, film.voice, film.hint) = (Some(4.0), None, 60.0);
    }
}
