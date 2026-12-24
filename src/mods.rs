//! Qué trae un mod descomprimido.
//!
//! Principal y +Fandubs: `<ranura>/<voz>/<idioma>/<hash>.patch_0`.
//! Ship & Air y Mission: `<ranura>/<idioma>/<hash>.patch_0`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const PATCH_STEM: &str = "9ba626afa44a3aa3";

pub fn patch0() -> String {
    format!("{PATCH_STEM}.patch_0")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Helldiver,
    Ship,
    Mission,
}

pub const KINDS: [Kind; 3] = [Kind::Helldiver, Kind::Ship, Kind::Mission];

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Kind::Helldiver => "helldiver",
            Kind::Ship => "ship",
            Kind::Mission => "mission",
        }
    }

    /// Carpeta que delata al mod. Mission usa `civilian_f` y no `seaf`: los
    /// anteriores a la versión 11 no van por actor y no sirven acá.
    fn marker(self) -> &'static str {
        match self {
            Kind::Helldiver => "female1",
            Kind::Ship => "eagle",
            Kind::Mission => "civilian_f",
        }
    }
}

pub fn kind_of(dir: &Path) -> Option<Kind> {
    KINDS.into_iter().find(|k| dir.join(k.marker()).is_dir())
}

/// Busca un mod en `dir` o hasta `depth` niveles más abajo, para que dé lo
/// mismo elegir la carpeta exacta o la que la contiene.
pub fn find_in(dir: &Path, depth: usize) -> Vec<(Kind, PathBuf)> {
    if let Some(kind) = kind_of(dir) {
        return vec![(kind, dir.to_path_buf())];
    }
    if depth == 0 {
        return Vec::new();
    }
    subdirs(dir).into_iter().flat_map(|name| find_in(&dir.join(name), depth - 1)).collect()
}

fn subdirs(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

/// La voz que cambia de idioma en cada línea: la mezcla viene hecha en el mod,
/// en los personajes que la tienen.
pub const RANDOM: &str = "random";

/// Si `slot` (de Ship & Air o Mission) trae esa mezcla.
pub fn has_random(dir: &Path, slot: &str) -> bool {
    dir.join(slot).join(RANDOM).join(patch0()).is_file()
}

/// Idiomas con patch dentro de `dir`. La mezcla va aparte: no es un idioma, y
/// solo entra al sorteo si el jugador lo pide.
pub fn langs_in(dir: &Path) -> Vec<String> {
    subdirs(dir)
        .into_iter()
        .filter(|l| l != RANDOM && dir.join(l).join(patch0()).is_file())
        .collect()
}

/// Si es la versión + Fandubs del principal: la que trae ruso o coreano.
pub fn has_fandubs(dir: &Path) -> bool {
    ["ru", "ko"].iter().any(|l| dir.join("male1/male1").join(l).is_dir())
}

/// `{ranura: idiomas}` de Ship & Air o Mission.
pub fn npc_slots(dir: &Path) -> BTreeMap<String, Vec<String>> {
    subdirs(dir)
        .into_iter()
        .map(|slot| {
            let langs = langs_in(&dir.join(&slot));
            (slot, langs)
        })
        .filter(|(_, langs)| !langs.is_empty())
        .collect()
}
