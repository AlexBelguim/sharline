use super::av1::{Decoder, Ivf};
use super::*;
use crate::app_tests::headless;
use crate::config::Cli;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};

/// One second of a test card, 128x72 at 24 pictures a second.
const CLIP: &[u8] = include_bytes!("test_clip.ivf");

fn clip_file() -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("vetf_film_{}.ivf", std::process::id()));
    std::fs::write(&path, CLIP).unwrap();
    path
}

#[test]
fn the_decoder_reads_every_picture() {
    let mut d = Decoder::new(Ivf::new(CLIP.to_vec()).unwrap(), 2).unwrap();
    assert_eq!(d.rate(), 24.0);
    let mut n = 0;
    while let Some(p) = d.next().unwrap() {
        assert_eq!((p.width, p.height), (128, 72));
        assert_eq!((p.y.len(), p.u.len(), p.v.len()), (128 * 72, 64 * 36, 64 * 36));
        let (lo, hi) = (p.y.iter().min().unwrap(), p.y.iter().max().unwrap());
        assert!(hi - lo > 100, "a test card, not a flat picture");
        n += 1;
    }
    assert_eq!(n, 24);
}

#[test]
fn broken_files_are_errors_not_panics() {
    assert!(Ivf::new(vec![]).is_err());
    assert!(Ivf::new(b"DKIF".to_vec()).is_err());
    assert!(Ivf::new(vec![0; 64]).is_err());
    // Cut short anywhere, or with its middle spoiled: it ends or says so.
    for cut in [33, 50, 200, CLIP.len() / 2, CLIP.len() - 3] {
        let mut d = Decoder::new(Ivf::new(CLIP[..cut].to_vec()).unwrap(), 1).unwrap();
        while let Ok(Some(_)) = d.next() {}
    }
    let mut bad = CLIP.to_vec();
    for i in (60..bad.len()).step_by(7) {
        bad[i] ^= 0x5a;
    }
    let mut d = Decoder::new(Ivf::new(bad).unwrap(), 1).unwrap();
    while let Ok(Some(_)) = d.next() {}
}

#[test]
fn the_reel_keeps_time_and_drops_late_pictures() {
    let mut reel = Reel::open(clip_file(), 2, 4);
    let wait = |reel: &mut Reel| {
        for _ in 0..500 {
            if reel.ready() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("the reel never had a picture");
    };
    wait(&mut reel);
    assert!(matches!(reel.at(0.0), Next::Picture(_)), "the first one at once");
    assert!(matches!(reel.at(0.01), Next::Same), "the second is not due");
    // Half a second later at once: whatever the worker has is used up to that moment, never past it.
    wait(&mut reel);
    let mut shown = 0;
    for i in 0..2000 {
        match reel.at(i as f64 / 100.0) {
            Next::Picture(_) => shown += 1,
            Next::Same => std::thread::sleep(std::time::Duration::from_millis(1)),
            Next::End => {
                assert!(i >= 100, "it ended at {} s", i as f64 / 100.0);
                assert!(shown > 5, "{shown}");
                return;
            }
        }
    }
    panic!("the reel never ended");
}

#[test]
fn a_missing_file_breaks_the_reel() {
    let mut reel = Reel::open("no/such/film.ivf".into(), 1, 2);
    for _ in 0..500 {
        reel.ready();
        if reel.broken().is_some() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    panic!("no error");
}

#[test]
fn the_clock_follows_the_sound() {
    assert_eq!(clock(1.0, 0.5, None), 1.5);
    assert_eq!(clock(1.0, 0.016, Some(5.0)), 5.0, "far off: at once");
    let near = clock(1.0, 0.016, Some(1.05));
    assert!(near > 1.016 && near < 1.05, "near: gently ({near})");
}

#[test]
fn the_data_names_the_intro() {
    let d = FilmData::embedded();
    assert!(d.films.iter().any(|f| f.id == "good_morning"));
    assert!(d.hold_s > 0.0 && d.threads > 0 && d.ahead > 0);
}

fn key(app: &mut App, code: KeyCode, state: ButtonState, repeat: bool) {
    let logical_key = Key::Character("x".into());
    app.world_mut().write_message(KeyboardInput {
        key_code: code,
        logical_key,
        state,
        text: None,
        repeat,
        window: Entity::PLACEHOLDER,
    });
}

/// Update until the film's answer, with real time for the worker thread; the answers so far.
fn answers(app: &mut App, max: usize) -> Vec<FilmEnded> {
    let mut cursor = app.world().resource::<Messages<FilmEnded>>().get_cursor_current();
    let mut got = Vec::new();
    for _ in 0..max {
        app.update();
        got.extend(cursor.read(app.world().resource::<Messages<FilmEnded>>()).cloned());
        if !got.is_empty() {
            return got;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    got
}

/// The whole game, headless: a film played out, one skipped, one missing, and what the menu notices of it.
#[test]
fn a_film_ends_once_and_the_menu_hears_nothing() {
    let _only_us = crate::user_config::TEST_CONFIG_DIR.lock().unwrap_or_else(|e| e.into_inner());
    let dir = std::env::temp_dir().join(format!("vetf_film_tests_{}", std::process::id()));
    // SAFETY: tests that touch VETF_CONFIG_DIR hold TEST_CONFIG_DIR while they run.
    unsafe { std::env::set_var("VETF_CONFIG_DIR", &dir) };
    let mut app = headless(Cli::default());
    for _ in 0..30 {
        app.update();
    }
    // (An absolute path wins over the asset folder it is joined to.)
    let clip = clip_file().to_string_lossy().into_owned();
    let film = |id: &str, picture: &str| FilmFiles { id: id.into(), picture: picture.into(), sound: "none.ogg".into() };
    app.world_mut().resource_mut::<FilmData>().films = vec![film("clip", &clip), film("gone", "no/such.ivf")];
    let play = |app: &mut App, id: &str| {
        app.world_mut().write_message(PlayFilm { id: id.into() });
    };
    let ended = |id: &str, how| vec![FilmEnded { id: id.into(), how }];

    // To its end, asked for twice: one film, one answer, and nothing of it is left.
    play(&mut app, "clip");
    play(&mut app, "clip");
    app.update();
    assert!(app.world().contains_resource::<Showing>() && app.world().resource::<SoundMix>().hushed);
    assert_eq!(answers(&mut app, 3000), ended("clip", Ending::Played));
    assert!(!app.world().contains_resource::<Showing>() && !app.world().resource::<SoundMix>().hushed);
    assert_eq!(answers(&mut app, 30), vec![], "answered once");
    let mut left = app.world_mut().query::<&MaterialNode<FilmMaterial>>();
    assert_eq!(left.iter(app.world()).count(), 0);

    // Missing and unknown films.
    play(&mut app, "gone");
    assert_eq!(answers(&mut app, 3000), ended("gone", Ending::Failed));
    play(&mut app, "never heard of it");
    assert_eq!(answers(&mut app, 30), ended("never heard of it", Ending::Failed));

    // ENTER held since before the film does not skip it; SPACE pressed and held during it does, and the menu sees neither.
    key(&mut app, KeyCode::Enter, ButtonState::Pressed, false);
    app.update();
    play(&mut app, "clip");
    app.update();
    let menu_sees = |app: &App| app.world().resource::<ButtonInput<KeyCode>>().get_pressed().count();
    key(&mut app, KeyCode::Enter, ButtonState::Pressed, true);
    key(&mut app, KeyCode::Space, ButtonState::Pressed, false);
    let started = app.world().resource::<Time<Real>>().elapsed_secs();
    let mut cursor = app.world().resource::<Messages<FilmEnded>>().get_cursor_current();
    let mut got = Vec::new();
    for _ in 0..200 {
        app.update();
        assert_eq!(menu_sees(&app), 0);
        got.extend(cursor.read(app.world().resource::<Messages<FilmEnded>>()).cloned());
        if !got.is_empty() {
            break;
        }
    }
    assert_eq!(got, ended("clip", Ending::Skipped));
    let took = app.world().resource::<Time<Real>>().elapsed_secs() - started;
    assert!((took - app.world().resource::<FilmData>().hold_s).abs() < 0.1, "skipped after {took} s");
    // Still held after the film: still not the menu's. Let go and pressed again: the menu's.
    key(&mut app, KeyCode::Space, ButtonState::Pressed, true);
    app.update();
    assert_eq!(menu_sees(&app), 0);
    key(&mut app, KeyCode::Space, ButtonState::Released, false);
    key(&mut app, KeyCode::Enter, ButtonState::Released, false);
    app.update();
    key(&mut app, KeyCode::ArrowDown, ButtonState::Pressed, false);
    app.update();
    assert_eq!(menu_sees(&app), 1);
}
