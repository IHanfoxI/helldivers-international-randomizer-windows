use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use hdi_core::ledger::{self, State};
use hdi_core::mods::{self, patch0};
use hdi_core::{draw, randomize, set_voice, Kind, Options, Pick, VoiceMode};

const LANGS: [&str; 9] = ["bp", "cn", "de", "es", "fr", "it", "jp", "ms", "us"];
const STREAM: u64 = 5785811756662211598;

/// Patch mínimo con una entrada de audio por id.
fn write_patch(dir: &Path, items: &[(u64, &[u8])]) {
    fs::create_dir_all(dir).unwrap();
    let (mut toc, mut stream) = (Vec::new(), Vec::new());
    for v in [0xF000_0011u32, 1, items.len() as u32, 0] {
        toc.extend(v.to_le_bytes());
    }
    toc.extend([0u8; 56 + 32]);
    let base = toc.len() + 80 * items.len() + 8;
    for (i, (id, data)) in items.iter().enumerate() {
        for v in [*id, STREAM, (base + 16 * i) as u64, stream.len() as u64, 0, 0, 0] {
            toc.extend(v.to_le_bytes());
        }
        for v in [12, data.len() as u32, 0, 16, 64, i as u32] {
            toc.extend(v.to_le_bytes());
        }
        stream.extend(*data);
        stream.resize(stream.len().next_multiple_of(16), 0);
    }
    toc.resize(base + 16 * items.len(), 7);
    fs::write(dir.join(patch0()), toc).unwrap();
    fs::write(dir.join(patch0() + ".stream"), stream).unwrap();
}

/// {id: audio} de un patch, leído sin usar el código que se prueba.
fn read_patch(path: &Path) -> BTreeMap<u64, Vec<u8>> {
    let toc = fs::read(path).unwrap();
    let stream = fs::read(path.with_file_name(format!(
        "{}.stream",
        path.file_name().unwrap().to_str().unwrap()
    )))
    .unwrap();
    let u32_ = |at: usize| u32::from_le_bytes(toc[at..at + 4].try_into().unwrap()) as usize;
    let u64_ = |at: usize| u64::from_le_bytes(toc[at..at + 8].try_into().unwrap());
    let start = 72 + 32 * u32_(4);
    (0..u32_(8))
        .map(|n| start + 80 * n)
        .map(|at| (u64_(at), stream[u64_(at + 24) as usize..][..u32_(at + 60)].to_vec()))
        .collect()
}

struct Setup {
    _tmp: tempfile::TempDir,
    game: PathBuf,
    dirs: BTreeMap<Kind, PathBuf>,
}

fn setup() -> Setup {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let game = root.join("data");
    fs::create_dir_all(&game).unwrap();
    for (s, slot) in draw::VOICES.iter().enumerate() {
        for voice in draw::VOICES {
            for lang in LANGS {
                let audio = format!("{voice} {lang}");
                let dir = root.join("hd").join(slot).join(voice).join(lang);
                write_patch(&dir, &[(s as u64, audio.as_bytes()), (100 + s as u64, b"igual")]);
            }
        }
    }
    for (s, slot) in ["eagle", "pelican", "buzzard"].iter().enumerate() {
        for lang in LANGS {
            write_patch(&root.join("ship").join(slot).join(lang), &[(200 + s as u64, lang.as_bytes())]);
        }
    }
    let dirs = [(Kind::Helldiver, root.join("hd")), (Kind::Ship, root.join("ship"))].into();
    Setup { game, dirs, _tmp: tmp }
}

fn patches(game: &Path) -> Vec<String> {
    let mut v: Vec<String> = fs::read_dir(game)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.contains(".patch_"))
        .collect();
    v.sort();
    v
}

#[test]
fn patch_carries_exactly_what_was_drawn() {
    let s = setup();
    let opts = Options { avoid_repeat: true, ..Default::default() };
    let picks = randomize(&s.game, &s.dirs, &opts, &mut fastrand::Rng::with_seed(1)).unwrap();
    let audio = read_patch(&s.game.join(patch0()));
    assert_eq!(audio.len(), 11);
    for (i, slot) in draw::VOICES.iter().enumerate() {
        let p = &picks[&Kind::Helldiver][*slot];
        let want = format!("{} {}", p.voice.as_ref().unwrap(), p.lang);
        assert_eq!(audio[&(i as u64)], want.as_bytes());
        assert_eq!(audio[&(100 + i as u64)], b"igual");
    }
    // "igual" va una sola vez en disco: 4 voces + 3 naves + 1 compartido.
    assert_eq!(fs::metadata(s.game.join(patch0() + ".stream")).unwrap().len(), 16 * 8);
    match ledger::state(&s.game) {
        State::Active(now) => assert_eq!(now, picks),
        _ => panic!("debería estar activo"),
    }
}

#[test]
fn one_mod_alone_keeps_the_other_and_leaves_one_patch() {
    let s = setup();
    fs::write(s.game.join("9ba626afa44a3aa3.patch_0"), "arsenal").unwrap();
    let mut rng = fastrand::Rng::with_seed(2);
    let first = randomize(&s.game, &s.dirs, &Options::default(), &mut rng).unwrap();
    let only: BTreeMap<_, _> = [(Kind::Ship, s.dirs[&Kind::Ship].clone())].into();
    let second = randomize(&s.game, &only, &Options::default(), &mut rng).unwrap();
    assert_eq!(patches(&s.game).len(), 3);
    let State::Active(now) = ledger::state(&s.game) else { panic!() };
    assert_eq!(now[&Kind::Helldiver], first[&Kind::Helldiver]);
    assert_eq!(now[&Kind::Ship], second[&Kind::Ship]);

    ledger::undo(&s.game).unwrap();
    assert_eq!(patches(&s.game), ["9ba626afa44a3aa3.patch_0"]);
    assert!(matches!(ledger::state(&s.game), State::Empty));
}

#[test]
fn never_deletes_a_patch_someone_else_rewrote() {
    let s = setup();
    let mut rng = fastrand::Rng::with_seed(3);
    randomize(&s.game, &s.dirs, &Options::default(), &mut rng).unwrap();
    fs::write(s.game.join(patch0()), "de arsenal").unwrap();
    assert!(matches!(ledger::state(&s.game), State::Replaced));
    randomize(&s.game, &s.dirs, &Options::default(), &mut rng).unwrap();
    assert_eq!(fs::read(s.game.join(patch0())).unwrap(), b"de arsenal");
    assert!(s.game.join("9ba626afa44a3aa3.patch_1").exists());
}

#[test]
fn a_broken_mod_leaves_the_previous_draw_alone() {
    let s = setup();
    let mut rng = fastrand::Rng::with_seed(4);
    randomize(&s.game, &s.dirs, &Options::default(), &mut rng).unwrap();
    let before = read_patch(&s.game.join(patch0()));
    for lang in LANGS {
        fs::write(s.dirs[&Kind::Ship].join("eagle").join(lang).join(patch0()), "x").unwrap();
    }
    assert!(randomize(&s.game, &s.dirs, &Options::default(), &mut rng).is_err());
    assert_eq!(read_patch(&s.game.join(patch0())), before);
    assert_eq!(fs::read_dir(&s.game).unwrap().count(), 3);
}

#[test]
fn draw_respects_the_options() {
    let s = setup();
    let hd = &s.dirs[&Kind::Helldiver];
    let mut rng = fastrand::Rng::with_seed(5);
    let kept = Pick { voice: Some("female1".into()), lang: "jp".into() };
    let opts = Options {
        excluded: [(Kind::Helldiver, ["cn", "us"].map(String::from).into())].into(),
        modes: [("purist".into(), VoiceMode::Own), ("female1".into(), VoiceMode::Gender)].into(),
        balance: true,
        avoid_repeat: true,
        mix: false,
        kept: [(Kind::Helldiver, [("male1".to_string(), kept.clone())].into())].into(),
    };
    for _ in 0..300 {
        let p = draw::draw(Kind::Helldiver, hd, &opts, &mut rng).unwrap();
        assert_eq!(p["male1"], kept);
        assert_eq!(p["purist"].voice.as_deref(), Some("purist"));
        assert!(!draw::is_male(p["female1"].voice.as_ref().unwrap()));
        let men = p.values().filter(|p| draw::is_male(p.voice.as_ref().unwrap())).count();
        assert_eq!(men, 2);
        let langs: BTreeSet<_> = p.values().map(|p| p.lang.as_str()).collect();
        assert_eq!(langs.len(), 4);
        assert!(!langs.contains("cn") && !langs.contains("us"));
    }
}

#[test]
fn more_slots_than_languages_spreads_them_evenly() {
    let s = setup();
    let opts = Options {
        excluded: [(Kind::Helldiver, LANGS[2..].iter().map(|l| l.to_string()).collect())].into(),
        avoid_repeat: true,
        ..Default::default()
    };
    let mut rng = fastrand::Rng::with_seed(6);
    let p = draw::draw(Kind::Helldiver, &s.dirs[&Kind::Helldiver], &opts, &mut rng).unwrap();
    assert_eq!(p.values().filter(|p| p.lang == "bp").count(), 2);
}

#[test]
fn each_mod_has_its_own_languages() {
    let s = setup();
    for slot in draw::VOICES {
        for voice in draw::VOICES {
            for lang in ["ru", "ko"] {
                let dir = s.dirs[&Kind::Helldiver].join(slot).join(voice).join(lang);
                write_patch(&dir, &[(1, lang.as_bytes())]);
            }
        }
    }
    // solo los doblajes de fans para los Helldivers; la nave sigue con todos
    let opts = Options {
        excluded: [(Kind::Helldiver, LANGS.map(String::from).into())].into(),
        avoid_repeat: true,
        ..Default::default()
    };
    let picks = randomize(&s.game, &s.dirs, &opts, &mut fastrand::Rng::with_seed(7)).unwrap();
    let count = |l: &str| picks[&Kind::Helldiver].values().filter(|p| p.lang == l).count();
    assert_eq!((count("ru"), count("ko")), (2, 2));
    assert_eq!(picks[&Kind::Ship].len(), 3);
    assert!(picks[&Kind::Ship].values().all(|p| LANGS.contains(&p.lang.as_str())));
}

/// El latino de fans solo trae las voces de mujer.
#[test]
fn a_language_without_every_voice() {
    let s = setup();
    let hd = &s.dirs[&Kind::Helldiver];
    for slot in draw::VOICES {
        for voice in ["female1", "female2"] {
            write_patch(&hd.join(slot).join(voice).join("la"), &[(1, b"la")]);
        }
    }
    let mut rng = fastrand::Rng::with_seed(10);
    let mut opts = Options {
        excluded: [(Kind::Helldiver, LANGS.map(String::from).into())].into(),
        balance: true,
        avoid_repeat: true,
        ..Default::default()
    };
    // solo latino: las cuatro ranuras suenan, con voces de mujer
    for _ in 0..50 {
        let p = draw::draw(Kind::Helldiver, hd, &opts, &mut rng).unwrap();
        assert_eq!(p.len(), 4);
        assert!(p.iter().all(|(slot, p)| p.lang == "la" && p.path(hd, slot).is_file()));
    }
    // una ranura que solo admite su voz de hombre se queda como estaba
    opts.modes.insert("male1".into(), VoiceMode::Own);
    let p = draw::draw(Kind::Helldiver, hd, &opts, &mut rng).unwrap();
    assert!(p.len() == 3 && !p.contains_key("male1"));
    // con todos los idiomas nunca sale una voz de hombre en latino
    let opts = Options { balance: true, avoid_repeat: true, ..Default::default() };
    let draws: Vec<_> =
        (0..300).map(|_| draw::draw(Kind::Helldiver, hd, &opts, &mut rng).unwrap()).collect();
    assert!(draws.iter().any(|p| p.values().any(|p| p.lang == "la")));
    for p in &draws {
        assert!(p.iter().all(|(slot, p)| p.path(hd, slot).is_file()));
        let men = p.values().filter(|p| draw::is_male(p.voice.as_ref().unwrap())).count();
        assert_eq!(men, 2);
    }
    // elegido a mano: cambia de voz solo si hace falta y si el menú lo permite
    let voice = |slot, lang, mode, now| draw::voice_for(hd, slot, lang, mode, now);
    assert_eq!(voice("male1", "la", VoiceMode::Any, Some("female2")), Some("female2"));
    assert_eq!(voice("male1", "la", VoiceMode::Any, Some("male1")), Some("female1"));
    assert_eq!(voice("male1", "la", VoiceMode::Gender, None), None);
    assert_eq!(voice("male1", "jp", VoiceMode::Any, Some("purist")), Some("purist"));
    assert_eq!(voice("male1", "jp", VoiceMode::Own, Some("purist")), Some("male1"));
}

#[test]
fn choosing_one_voice_leaves_the_others_alone() {
    let s = setup();
    let ship = &s.dirs[&Kind::Ship];
    let jp = Pick { voice: None, lang: "jp".into() };
    // sin sorteo previo: solo cambia esa
    let now = set_voice(&s.game, Kind::Ship, ship, "eagle", &jp).unwrap();
    assert_eq!(now, [(Kind::Ship, [("eagle".to_string(), jp.clone())].into())].into());
    assert_eq!(read_patch(&s.game.join(patch0())).len(), 1);

    let rng = &mut fastrand::Rng::with_seed(8);
    let mut want = randomize(&s.game, &s.dirs, &Options::default(), rng).unwrap();
    let other = if want[&Kind::Ship]["eagle"].lang == "jp" { "de" } else { "jp" };
    let pick = Pick { voice: None, lang: other.into() };
    want.get_mut(&Kind::Ship).unwrap().insert("eagle".into(), pick.clone());
    assert_eq!(set_voice(&s.game, Kind::Ship, ship, "eagle", &pick).unwrap(), want);
    assert_eq!(patches(&s.game).len(), 2);
    assert_eq!(read_patch(&s.game.join(patch0()))[&200], other.as_bytes());

    // la mezcla por línea se puede elegir a mano y no es un idioma más
    write_patch(&ship.join("eagle").join("random"), &[(200, b"mezcla")]);
    assert!(mods::has_random(ship, "eagle") && !mods::has_random(ship, "pelican"));
    assert!(!mods::npc_slots(ship)["eagle"].iter().any(|l| l == "random"));
    let mix = Pick { voice: None, lang: "random".into() };
    want.get_mut(&Kind::Ship).unwrap().insert("eagle".into(), mix.clone());
    assert_eq!(set_voice(&s.game, Kind::Ship, ship, "eagle", &mix).unwrap(), want);
    assert_eq!(read_patch(&s.game.join(patch0()))[&200], b"mezcla");

    // un idioma que el mod no trae no rompe lo que había
    let ru = Pick { voice: None, lang: "ru".into() };
    assert!(set_voice(&s.game, Kind::Ship, ship, "eagle", &ru).is_err());
    assert_eq!(ledger::picks(&s.game), want);
}

#[test]
fn the_mix_is_drawn_only_when_asked() {
    let s = setup();
    let ship = &s.dirs[&Kind::Ship];
    write_patch(&ship.join("eagle").join("random"), &[(200, b"mezcla")]);
    let mut rng = fastrand::Rng::with_seed(9);
    for mix in [false, true] {
        let opts = Options { mix, avoid_repeat: true, ..Default::default() };
        let draws: Vec<_> =
            (0..200).map(|_| draw::draw(Kind::Ship, ship, &opts, &mut rng).unwrap()).collect();
        assert_eq!(draws.iter().any(|p| p["eagle"].lang == "random"), mix);
        assert!(draws.iter().all(|p| p["pelican"].lang != "random"));
    }
}

#[test]
fn finds_mods_inside_a_parent_folder() {
    let s = setup();
    let parent = s.dirs[&Kind::Ship].parent().unwrap();
    let found: BTreeMap<_, _> = mods::find_in(parent, 1).into_iter().collect();
    assert_eq!(found, s.dirs);
}
