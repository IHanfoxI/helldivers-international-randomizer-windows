//! Lógica del Randomizer, sin nada de interfaz: leer los mods ya
//! descomprimidos, sortear, y escribir UN patch en la carpeta data/ del juego.

pub mod detect;
pub mod draw;
pub mod ledger;
pub mod mods;
pub mod patch;
pub mod sample;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::Result;

pub use draw::{Options, Pick, VoiceMode};
pub use mods::{Kind, KINDS};

/// Lo que salió para cada mod: ranura -> resultado.
pub type Picks = BTreeMap<String, Pick>;

/// Errores que la interfaz explica con un texto propio; el resto llega como
/// `anyhow` genérico.
#[derive(Debug)]
pub enum Problem {
    /// El juego (u otro programa) tiene abierto el patch anterior.
    FilesInUse,
    /// Un patch del mod no se puede leer.
    BrokenMod(PathBuf),
    /// La carpeta no trae nada que sortear.
    NothingToDraw,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Problem::FilesInUse => write!(f, "los archivos del juego están en uso"),
            Problem::BrokenMod(p) => write!(f, "patch dañado: {}", p.display()),
            Problem::NothingToDraw => write!(f, "no hay voces que sortear"),
        }
    }
}

impl std::error::Error for Problem {}

/// Sortea los mods de `dirs` y escribe el patch. Los mods que no están en
/// `dirs` conservan lo que les tocó en la corrida anterior.
pub fn randomize(
    game_dir: &Path,
    dirs: &BTreeMap<Kind, PathBuf>,
    opts: &Options,
    rng: &mut fastrand::Rng,
) -> Result<BTreeMap<Kind, Picks>> {
    let mut results = BTreeMap::new();
    let mut parts = BTreeMap::new();
    for (&kind, dir) in dirs {
        let picks = draw::draw(kind, dir, opts, rng)?;
        parts.insert(kind, picks.iter().map(|(slot, p)| p.path(dir, slot)).collect());
        results.insert(kind, picks);
    }
    ledger::write(game_dir, parts)?;
    Ok(results)
}

/// Pone en una ranura la voz elegida a mano, sin mover ninguna otra. Devuelve
/// todo lo que queda sonando.
pub fn set_voice(
    game_dir: &Path,
    kind: Kind,
    dir: &Path,
    slot: &str,
    pick: &Pick,
) -> Result<BTreeMap<Kind, Picks>> {
    let path = pick.path(dir, slot);
    if !path.is_file() {
        return Err(Problem::BrokenMod(path).into());
    }
    let mut paths = ledger::parts(game_dir, kind);
    paths.retain(|p| p.is_file() && Pick::from_path(kind, p).is_some_and(|(s, _)| s != slot));
    paths.push(path);
    ledger::write(game_dir, [(kind, paths)].into())?;
    Ok(ledger::picks(game_dir))
}
