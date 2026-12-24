//! Encontrar solo la carpeta del juego y las de los mods.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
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
            ".steam/root",
            ".steam/debian-installation",
            ".var/app/com.valvesoftware.Steam/.local/share/Steam",
            "snap/steam/common/.local/share/Steam",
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

const GAME_URL: &str = "steam://rungameid/553850";
const FLATPAK_STEAM: &str = ".var/app/com.valvesoftware.Steam";

/// Cómo abrir el juego en Linux. Se llama a Steam directo porque `xdg-open`
/// depende de que el escritorio tenga registrado `steam://`, y no siempre está.
/// `None`: no hay Steam a la vista.
pub fn play_command(game_dir: &Path) -> Option<Command> {
    let native = std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("steam").is_file()));
    let flatpak = home().is_some_and(|h| h.join(FLATPAK_STEAM).is_dir());
    let mut cmd = if flatpak && (!native || game_dir.to_string_lossy().contains(FLATPAK_STEAM)) {
        let mut cmd = Command::new("flatpak");
        cmd.args(["run", "com.valvesoftware.Steam"]);
        cmd
    } else if native {
        Command::new("steam")
    } else {
        return None;
    };
    cmd.arg(GAME_URL);
    Some(cmd)
}

/// La carpeta de descargas según el escritorio: en Linux cambia de nombre con
/// el idioma ("Descargas", "Téléchargements") y queda anotada en
/// `user-dirs.dirs` como `XDG_DOWNLOAD_DIR="$HOME/Descargas"`.
fn xdg_downloads(user_dirs: &str, home: &Path) -> Option<PathBuf> {
    let value = user_dirs
        .lines()
        .find_map(|l| l.trim().strip_prefix("XDG_DOWNLOAD_DIR="))?
        .trim_matches('"');
    Some(match value.strip_prefix("$HOME") {
        Some(rest) => home.join(rest.trim_start_matches('/')),
        None => PathBuf::from(value),
    })
}

/// Dónde suelen quedar los mods descomprimidos: Arsenal, al lado de este
/// programa, y Descargas.
fn mod_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    // Según la instalación, Arsenal guarda en Local o en Roaming.
    let configs: Vec<PathBuf> = if cfg!(windows) {
        ["LOCALAPPDATA", "APPDATA"].iter().filter_map(std::env::var_os).map(PathBuf::from).collect()
    } else {
        let xdg = std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).filter(|p| p.is_absolute());
        xdg.into_iter().chain(home().map(|h| h.join(".config"))).collect()
    };
    roots.extend(configs.iter().map(|c| c.join("hd2arsenal").join("mods")));
    roots.extend(std::env::current_exe().ok().and_then(|e| Some(e.parent()?.to_path_buf())));
    if let Some(home) = home() {
        roots.extend(configs.iter().find_map(|c| {
            xdg_downloads(&std::fs::read_to_string(c.join("user-dirs.dirs")).ok()?, &home)
        }));
        roots.push(home.join("Downloads"));
    }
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

    #[test]
    fn reads_the_translated_downloads_folder() {
        let home = Path::new("/home/diver");
        let dirs = "# comentario\nXDG_DESKTOP_DIR=\"$HOME/Escritorio\"\nXDG_DOWNLOAD_DIR=\"$HOME/Descargas\"\n";
        assert_eq!(xdg_downloads(dirs, home), Some(home.join("Descargas")));
        let other = "XDG_DOWNLOAD_DIR=\"/mnt/datos/bajadas\"";
        assert_eq!(xdg_downloads(other, home), Some(PathBuf::from("/mnt/datos/bajadas")));
        assert_eq!(xdg_downloads("", home), None);
    }
}
