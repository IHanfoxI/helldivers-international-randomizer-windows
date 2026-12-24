//! `randomizer_config.json`, con los mismos nombres que la versión en Python
//! para que nadie tenga que elegir sus carpetas de nuevo.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use hdi_core::{Kind, VoiceMode, KINDS};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub ui_lang: String,
    pub game_dir: PathBuf,
    pub mod_dir: PathBuf,
    pub ship_dir: PathBuf,
    pub mission_dir: PathBuf,
    /// Idiomas fuera del sorteo, por mod ("helldiver", "ship", "mission").
    pub excluded: BTreeMap<String, BTreeSet<String>>,
    /// Hasta la 2.0 era una sola lista para los tres mods. Solo se lee.
    #[serde(skip_serializing)]
    pub excluded_langs: BTreeSet<String>,
    pub slot_modes: BTreeMap<String, VoiceMode>,
    pub balance_genders: bool,
    pub avoid_repeat_langs: bool,
    pub include_random: bool,
    /// Ranuras conservadas, como "helldiver/male1".
    pub kept: BTreeSet<String>,
}

impl Config {
    fn path() -> PathBuf {
        crate::beside_exe("randomizer_config.json")
    }

    /// `None` si nunca se usó el programa en esta carpeta.
    pub fn load() -> Option<Self> {
        Self::parse(&std::fs::read_to_string(Self::path()).ok()?)
    }

    fn parse(text: &str) -> Option<Self> {
        let mut cfg: Self = serde_json::from_str(text).ok()?;
        let old = std::mem::take(&mut cfg.excluded_langs);
        if cfg.excluded.is_empty() && !old.is_empty() {
            cfg.excluded = KINDS.map(|k| (k.key().to_string(), old.clone())).into();
        }
        Some(cfg)
    }

    pub fn is_excluded(&self, kind: Kind, lang: &str) -> bool {
        self.excluded.get(kind.key()).is_some_and(|e| e.contains(lang))
    }

    pub fn save(&self) {
        if let Ok(text) = serde_json::to_vec_pretty(self) {
            let _ = std::fs::write(Self::path(), text);
        }
    }

    pub fn dir_mut(&mut self, kind: Kind) -> &mut PathBuf {
        match kind {
            Kind::Helldiver => &mut self.mod_dir,
            Kind::Ship => &mut self.ship_dir,
            Kind::Mission => &mut self.mission_dir,
        }
    }

    pub fn dir(&self, kind: Kind) -> Option<&PathBuf> {
        let dir = match kind {
            Kind::Helldiver => &self.mod_dir,
            Kind::Ship => &self.ship_dir,
            Kind::Mission => &self.mission_dir,
        };
        (hdi_core::mods::kind_of(dir) == Some(kind)).then_some(dir)
    }

    pub fn game(&self) -> Option<&PathBuf> {
        hdi_core::detect::is_game_dir(&self.game_dir).then_some(&self.game_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_single_language_list_of_2_0_becomes_one_per_mod() {
        let cfg = Config::parse(r#"{"excluded_langs": ["cn", "ru"]}"#).unwrap();
        for kind in KINDS {
            assert!(cfg.is_excluded(kind, "cn") && !cfg.is_excluded(kind, "us"));
        }
        let mut cfg = cfg;
        cfg.excluded.get_mut("ship").unwrap().remove("cn");
        let again = Config::parse(&serde_json::to_string(&cfg).unwrap()).unwrap();
        assert!(!again.is_excluded(Kind::Ship, "cn") && again.is_excluded(Kind::Mission, "cn"));
    }
}
