//! El patch que dejamos en data/ y la nota de qué trae.
//!
//! La nota (`helldivers_intl_randomizer.json`) usa el mismo formato que las
//! versiones en Python, así que al actualizar se limpia solo lo que dejaron.
//! `files` = lo que escribimos, con tamaño y fecha; `parts` = de qué patches
//! del mod salió, para poder sortear un mod suelto sin perder los otros.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::mods::{Kind, KINDS, PATCH_STEM};
use crate::{patch, Pick, Picks, Problem};

const FILE: &str = "helldivers_intl_randomizer.json";

type Stamp = (u64, u64);

#[derive(Default, Serialize, Deserialize)]
struct Ledger {
    files: BTreeMap<String, Stamp>,
    #[serde(default)]
    parts: BTreeMap<String, Vec<PathBuf>>,
}

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = path.metadata().ok()?;
    let time = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((meta.len(), time.as_nanos() as u64))
}

fn load(game_dir: &Path) -> Ledger {
    let Ok(text) = std::fs::read_to_string(game_dir.join(FILE)) else {
        return Ledger::default();
    };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        // Formato de la 1.0: solo {nombre: sello}.
        Ledger { files: serde_json::from_str(&text).unwrap_or_default(), parts: BTreeMap::new() }
    })
}

fn save(game_dir: &Path, ledger: &Ledger) -> Result<()> {
    std::fs::write(game_dir.join(FILE), serde_json::to_vec(ledger)?).context(FILE)
}

/// Borra lo que escribimos antes. Solo si calzan tamaño y fecha: un Deploy del
/// mod manager puede haber reusado ese número para un patch suyo.
fn remove_own(game_dir: &Path, ledger: &Ledger) -> Result<()> {
    for (name, was) in &ledger.files {
        let path = game_dir.join(name);
        if stamp(&path) != Some(*was) {
            continue;
        }
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(Problem::FilesInUse.into()),
            _ => {}
        }
    }
    Ok(())
}

/// Un número más que el patch más alto, para ganar en la cadena.
fn next_number(game_dir: &Path) -> Result<u32> {
    let prefix = format!("{PATCH_STEM}.patch_");
    Ok(std::fs::read_dir(game_dir)?
        .flatten()
        .filter_map(|e| e.file_name().to_str()?.strip_prefix(&prefix)?.parse::<u32>().ok())
        .max()
        .map_or(0, |n| n + 1))
}

/// Escribe el patch con `new_parts` más lo que ya tenían los demás mods.
/// Siempre es uno solo, para no dejar huecos en la cadena `.patch_N`.
pub fn write(game_dir: &Path, new_parts: BTreeMap<Kind, Vec<PathBuf>>) -> Result<()> {
    let old = load(game_dir);
    let mut parts = old.parts.clone();
    parts.retain(|_, paths| paths.iter().all(|p| p.is_file()));
    parts.extend(new_parts.into_iter().map(|(k, v)| (k.key().to_string(), v)));
    let sources: Vec<PathBuf> =
        KINDS.iter().filter_map(|k| parts.get(k.key())).flatten().cloned().collect();

    // Primero a un temporal: si algo falla, el sorteo anterior sigue intacto.
    let tmp = [game_dir.join("hdi_randomizer.tmp"), game_dir.join("hdi_randomizer.stream.tmp")];
    let result = patch::merge(&sources, &tmp[0], &tmp[1]).and_then(|_| {
        remove_own(game_dir, &old)?;
        let name = format!("{PATCH_STEM}.patch_{}", next_number(game_dir)?);
        let toc = game_dir.join(&name);
        let stream = patch::stream_path(&toc);
        std::fs::rename(&tmp[1], &stream)?;
        std::fs::rename(&tmp[0], &toc)?;
        let files = [(name.clone(), &toc), (name + ".stream", &stream)]
            .into_iter()
            .filter_map(|(n, p)| Some((n, stamp(p)?)))
            .collect();
        save(game_dir, &Ledger { files, parts })
    });
    if result.is_err() {
        for t in &tmp {
            let _ = std::fs::remove_file(t);
        }
    }
    result
}

/// Saca nuestras voces: el juego vuelve a lo que puso el mod manager.
pub fn undo(game_dir: &Path) -> Result<()> {
    remove_own(game_dir, &load(game_dir))?;
    match std::fs::remove_file(game_dir.join(FILE)) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e).context(FILE),
        _ => Ok(()),
    }
}

pub enum State {
    /// Nunca se sorteó acá (o se deshizo).
    Empty,
    Active(BTreeMap<Kind, Picks>),
    /// Se sorteó, pero después otro programa pisó o borró el patch.
    Replaced,
}

/// Qué está sonando ahora según la carpeta del juego.
pub fn state(game_dir: &Path) -> State {
    let ledger = load(game_dir);
    if ledger.files.is_empty() {
        return State::Empty;
    }
    if ledger.files.iter().any(|(n, was)| stamp(&game_dir.join(n)) != Some(*was)) {
        return State::Replaced;
    }
    State::Active(picks_of(&ledger))
}

/// Lo último que se eligió, siga puesto en el juego o no.
pub fn picks(game_dir: &Path) -> BTreeMap<Kind, Picks> {
    picks_of(&load(game_dir))
}

/// De qué patches de `kind` salió lo último que se escribió.
pub(crate) fn parts(game_dir: &Path, kind: Kind) -> Vec<PathBuf> {
    load(game_dir).parts.remove(kind.key()).unwrap_or_default()
}

fn picks_of(ledger: &Ledger) -> BTreeMap<Kind, Picks> {
    KINDS
        .into_iter()
        .filter_map(|k| {
            let paths = ledger.parts.get(k.key())?;
            Some((k, paths.iter().filter_map(|p| Pick::from_path(k, p)).collect()))
        })
        .collect()
}
