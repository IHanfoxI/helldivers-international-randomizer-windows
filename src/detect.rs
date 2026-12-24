//! Encontrar solo la carpeta del juego y las de los mods.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::mods::{self, Kind};

pub fn is_game_dir(dir: &Path) -> bool {
    dir.join("bundles.nxa").is_file()
}

/// Acepta la carpeta data/ o la del juego que la contiene.
pub fn game_dir_from(dir: &Path) -> Option<PathBuf> {
    [dir.to_path_buf(), dir.join("data")].into_iter().find(|d| is_game_dir(d))
}

fn home() -> Option<PathBuf> {
    std::env::home_dir()
}

fn steam_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    #[cfg(windows)]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        if let Ok(path) = winreg::RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey("Software\\Valve\\Steam")
            .and_then(|k| k.get_value::<String, _>("SteamPath"))
        {
            roots.push(PathBuf::from(path));
        }
        roots.push(PathBuf::from("C:\\Program Files (x86)\\Steam"));
    }
    if cfg!(unix)
        && let Some(home) = home()
    {
        for p in [
            ".local/share/Steam",
            ".steam/steam",
            ".var/app/com.valvesoftware.Steam/.local/share/Steam",
        ] {
            roots.push(home.join(p));
        }
    }
    roots
}

/// Rutas de `libraryfolders.vdf`: líneas `"path"  "D:\\SteamLibrary"`.
fn library_paths(vdf: &str) -> Vec<PathBuf> {
    vdf.lines()
        .filter_map(|line| {
            let mut quoted = line.split('"').skip(1).step_by(2);
            (quoted.next()? == "path").then_some(())?;
            Some(PathBuf::from(quoted.next()?.replace("\\\\", "\\")))
        })
        .collect()
}

pub fn find_game() -> Option<PathBuf> {
    steam_roots()
        .into_iter()
        .flat_map(|root| {
            let vdf = std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf"));
            let mut libs = library_paths(&vdf.unwrap_or_default());
            libs.insert(0, root);
            libs
        })
        .map(|lib| lib.join("steamapps").join("common").join("Helldivers 2").join("data"))
        .find(|d| is_game_dir(d))
}

/// Dónde suelen quedar los mods descomprimidos: Arsenal, al lado de este
/// programa, y Descargas.
fn mod_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    // Según la instalación, Arsenal guarda en Local o en Roaming.
    let configs: Vec<PathBuf> = if cfg!(windows) {
        ["LOCALAPPDATA", "APPDATA"].iter().filter_map(std::env::var_os).map(PathBuf::from).collect()
    } else {
        home().map(|h| h.join(".config")).into_iter().collect()
    };
    roots.extend(configs.iter().map(|c| c.join("hd2arsenal").join("mods")));
    roots.extend(std::env::current_exe().ok().and_then(|e| Some(e.parent()?.to_path_buf())));
    roots.extend(home().map(|h| h.join("Downloads")));
    roots
}

/// El mod más reciente de cada tipo. Los de Arsenal tienen prioridad: son los
/// que el jugador mantiene al día. Entre el principal y su versión + Fandubs
/// gana Fandubs, que trae lo mismo y dos idiomas más.
pub fn find_mods() -> BTreeMap<Kind, PathBuf> {
    let mut found = BTreeMap::new();
    for root in mod_roots() {
        let mut newest: BTreeMap<Kind, ((bool, SystemTime), PathBuf)> = BTreeMap::new();
        for (kind, dir) in mods::find_in(&root, 2) {
            let time = dir
                .join("manifest.json")
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(SystemTime::UNIX_EPOCH);
            let rank = (mods::has_fandubs(&dir), time);
            if newest.get(&kind).is_none_or(|(r, _)| rank > *r) {
                newest.insert(kind, (rank, dir));
            }
        }
        for (kind, (_, dir)) in newest {
            found.entry(kind).or_insert(dir);
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_library_folders() {
        let vdf = "\"libraryfolders\"\n{\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"\n\
                   \t\t\"label\"\t\t\"\"\n\t}\n}";
        assert_eq!(library_paths(vdf), [PathBuf::from("D:\\SteamLibrary")]);
    }
}
