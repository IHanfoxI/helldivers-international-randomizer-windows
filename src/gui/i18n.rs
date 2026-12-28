//! Textos de la interfaz (assets/i18n.json), uno por idioma.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use hdi_core::{draw, Kind};
use serde::Deserialize;

/// Orden del selector de idioma.
pub const UI_LANGS: [&str; 11] =
    ["us", "es", "ms", "bp", "fr", "de", "it", "ru", "jp", "cn", "ko"];
/// Orden de las banderas. Los tres últimos son doblajes de fans.
pub const VOICE_LANGS: [&str; 12] =
    ["us", "es", "ms", "bp", "fr", "de", "it", "jp", "cn", "ru", "ko", "la"];

#[derive(Deserialize)]
pub struct Strings {
    pub endonym: String,
    text: BTreeMap<String, String>,
    langs: BTreeMap<String, String>,
    man: String,
    woman: String,
    npc: BTreeMap<String, String>,
    role: BTreeMap<String, String>,
    gender: BTreeMap<String, String>,
}

static ALL: LazyLock<BTreeMap<String, Strings>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/i18n.json")).expect("i18n.json")
});

pub fn get(lang: &str) -> &'static Strings {
    ALL.get(lang).unwrap_or(&ALL["us"])
}

pub fn system_lang() -> &'static str {
    let locale = sys_locale::get_locale().unwrap_or_default().to_lowercase();
    match locale.get(..2).unwrap_or("") {
        "es" if locale == "es" || locale.contains("es-es") => "es",
        "es" => "ms",
        "pt" => "bp",
        "fr" => "fr",
        "de" => "de",
        "it" => "it",
        "ru" => "ru",
        "ja" => "jp",
        "zh" => "cn",
        "ko" => "ko",
        _ => "us",
    }
}

impl Strings {
    pub fn t(&self, key: &str) -> &str {
        &self.text[key]
    }

    pub fn with(&self, key: &str, value: &str) -> String {
        let text = self.t(key);
        ["{n}", "{v}", "{e}"].iter().fold(text.to_string(), |t, k| t.replace(k, value))
    }

    pub fn lang<'a>(&'a self, code: &'a str) -> &'a str {
        self.langs.get(code).map_or(code, String::as_str)
    }

    pub fn tab(&self, kind: Kind) -> &str {
        match kind {
            Kind::Helldiver => "Helldivers",
            Kind::Ship => self.t("tab_ship"),
            Kind::Mission => self.t("tab_mission"),
        }
    }

    /// "Hombre 1", "Mujer 2".
    pub fn voice(&self, short: &str) -> String {
        let word = if draw::is_male(short) { &self.man } else { &self.woman };
        let number = if matches!(short, "purist" | "female2") { 2 } else { 1 };
        // japonés y chino no separan el número con un espacio
        let space = if word.starts_with(['男', '女']) { "" } else { " " };
        format!("{word}{space}{number}")
    }

    /// Nombre de una ranura de Ship & Air o Mission.
    pub fn npc(&self, slot: &str) -> String {
        let name = |k: &str| self.npc.get(k).cloned().unwrap_or_else(|| k.to_string());
        let mut parts = slot.split('_');
        match (parts.next(), parts.next(), parts.next()) {
            (Some("seaf"), Some(role), Some(g)) => {
                let role = self.role.get(role).map_or(role, String::as_str);
                format!("{role} ({})", self.gender.get(g).map_or(g, String::as_str))
            }
            (Some("civilian"), Some(g), None) => {
                format!("{} ({})", name("civilian"), self.gender.get(g).map_or(g, String::as_str))
            }
            _ => name(slot),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_text() {
        let english = &ALL["us"];
        for lang in UI_LANGS {
            let s = &ALL[lang];
            assert!(s.text.keys().eq(english.text.keys()), "{lang}");
            assert!(s.npc.keys().eq(english.npc.keys()), "{lang}");
            assert!(VOICE_LANGS.iter().all(|l| s.langs.contains_key(*l)), "{lang}");
            assert!(s.langs.contains_key(hdi_core::mods::RANDOM), "{lang}");
            for (key, text) in &english.text {
                let marks = |t: &str| ["{n}", "{v}", "{e}"].map(|m| t.contains(m));
                assert_eq!(marks(text), marks(&s.text[key]), "{lang}/{key}");
            }
        }
    }
}
