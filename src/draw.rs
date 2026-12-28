//! El sorteo.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::mods::{self, Kind};
use crate::{Picks, Problem};

/// Las cuatro voces de Helldiver, en el orden en que se muestran: hombre 1 y
/// 2, mujer 1 y 2. `purist` es el nombre interno de hombre 2 en todo el mod.
pub const VOICES: [&str; 4] = ["male1", "purist", "female1", "female2"];

pub fn is_male(voice: &str) -> bool {
    matches!(voice, "male1" | "purist")
}

/// Cuánto puede alejarse la voz de una ranura de la original.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VoiceMode {
    Own,
    Gender,
    #[default]
    Any,
}

impl VoiceMode {
    pub fn candidates(self, slot: &str) -> Vec<&'static str> {
        VOICES
            .into_iter()
            .filter(|v| match self {
                VoiceMode::Own => *v == slot,
                VoiceMode::Gender => is_male(v) == is_male(slot),
                VoiceMode::Any => true,
            })
            .collect()
    }
}

/// Resultado de una ranura. `voice` solo existe en el mod de Helldivers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pick {
    pub voice: Option<String>,
    pub lang: String,
}

impl Pick {
    pub fn path(&self, mod_dir: &Path, slot: &str) -> PathBuf {
        let mut p = mod_dir.join(slot);
        if let Some(v) = &self.voice {
            p.push(v);
        }
        p.join(&self.lang).join(mods::patch0())
    }

    /// Lo contrario de `path`: qué ranura y qué resultado nombra una ruta.
    pub fn from_path(kind: Kind, path: &Path) -> Option<(String, Pick)> {
        let mut up = path.parent()?.iter().rev().map(|s| s.to_string_lossy().into_owned());
        let lang = up.next()?;
        let voice = if kind == Kind::Helldiver { Some(up.next()?) } else { None };
        Some((up.next()?, Pick { voice, lang }))
    }
}

#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Idiomas fuera del sorteo, por mod: no todos traen los mismos.
    pub excluded: BTreeMap<Kind, BTreeSet<String>>,
    pub modes: BTreeMap<String, VoiceMode>,
    /// Que siempre suenen dos voces de hombre y dos de mujer.
    pub balance: bool,
    pub avoid_repeat: bool,
    /// Que la mezcla del mod entre al sorteo, como un idioma más.
    pub mix: bool,
    /// Ranuras que el jugador decidió conservar.
    pub kept: BTreeMap<Kind, Picks>,
}

const TRIES: usize = 500;

/// Voz con que `slot` puede sonar en `lang` sin salirse de `mode`: `now` si
/// sirve, después la propia de la ranura y después cualquier otra.
pub fn voice_for(
    dir: &Path,
    slot: &str,
    lang: &str,
    mode: VoiceMode,
    now: Option<&str>,
) -> Option<&'static str> {
    let mut c = mode.candidates(slot);
    c.retain(|v| dir.join(slot).join(v).join(lang).join(mods::patch0()).is_file());
    [now, Some(slot)]
        .into_iter()
        .flatten()
        .find_map(|want| c.iter().find(|v| **v == want))
        .or(c.first())
        .copied()
}

pub fn draw(kind: Kind, dir: &Path, opts: &Options, rng: &mut fastrand::Rng) -> Result<Picks> {
    // Lo conservado solo vale si el mod todavía lo trae (pudo cambiar de carpeta).
    let kept: Picks = opts
        .kept
        .get(&kind)
        .into_iter()
        .flatten()
        .filter(|(slot, p)| p.path(dir, slot).is_file())
        .map(|(s, p)| (s.clone(), p.clone()))
        .collect();

    let mut voices: BTreeMap<String, String> = BTreeMap::new();
    let mut pools: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if kind == Kind::Helldiver {
        voices = draw_voices(dir, opts, &kept, rng);
        for (slot, voice) in &voices {
            pools.insert(slot.clone(), mods::langs_in(&dir.join(slot).join(voice)));
        }
    } else {
        pools = mods::npc_slots(dir);
        for (slot, langs) in &mut pools {
            if opts.mix && mods::has_random(dir, slot) {
                langs.push(mods::RANDOM.to_string());
            }
        }
    }
    let excluded = opts.excluded.get(&kind);
    pools.retain(|slot, langs| {
        langs.retain(|l| !excluded.is_some_and(|e| e.contains(l)));
        !kept.contains_key(slot) && !langs.is_empty()
    });

    let used: Vec<&str> = kept.values().map(|p| p.lang.as_str()).collect();
    let langs = draw_langs(&pools, &used, opts.avoid_repeat, rng);
    let mut picks = kept;
    for (slot, lang) in langs {
        let voice = voices.get(&slot).cloned();
        picks.insert(slot, Pick { voice, lang });
    }
    if picks.is_empty() {
        return Err(Problem::NothingToDraw.into());
    }
    Ok(picks)
}

/// Voz de cada ranura. El 2 y 2 se busca reintentando; si las ranuras
/// conservadas lo hacen imposible, queda lo más parejo que salga.
///
/// No todas las voces existen en todos los idiomas (el latino de fans solo
/// tiene las de mujer): si alguna de las permitidas suena en un idioma del
/// sorteo, las que no quedan fuera.
fn draw_voices(
    dir: &Path,
    opts: &Options,
    kept: &Picks,
    rng: &mut fastrand::Rng,
) -> BTreeMap<String, String> {
    let excluded = opts.excluded.get(&Kind::Helldiver);
    let candidates = VOICES.map(|slot| {
        let all = opts.modes.get(slot).copied().unwrap_or_default().candidates(slot);
        let mut heard = all.clone();
        heard.retain(|v| {
            mods::langs_in(&dir.join(slot).join(v))
                .iter()
                .any(|l| !excluded.is_some_and(|e| e.contains(l)))
        });
        (slot, if heard.is_empty() { all } else { heard })
    });
    let mut best = (usize::MAX, BTreeMap::new());
    for _ in 0..TRIES {
        let voices: BTreeMap<String, String> = candidates
            .iter()
            .map(|(slot, c)| {
                let voice = kept.get(*slot).and_then(|p| p.voice.clone()).unwrap_or_else(|| {
                    c[rng.usize(..c.len())].to_string()
                });
                (slot.to_string(), voice)
            })
            .collect();
        let off = voices.values().filter(|v| is_male(v)).count().abs_diff(2);
        if !opts.balance || off == 0 {
            return voices;
        }
        if off < best.0 {
            best = (off, voices);
        }
    }
    best.1
}

/// Idioma de cada ranura. Con `avoid_repeat` se queda con el sorteo que menos
/// repite: cero si alcanzan los idiomas, y si no alcanzan (Mission tiene más
/// ranuras que idiomas) los reparte parejos en vez de fallar.
fn draw_langs(
    pools: &BTreeMap<String, Vec<String>>,
    used: &[&str],
    avoid_repeat: bool,
    rng: &mut fastrand::Rng,
) -> BTreeMap<String, String> {
    if !avoid_repeat {
        return pools.iter().map(|(s, p)| (s.clone(), p[rng.usize(..p.len())].clone())).collect();
    }
    let mut best = (usize::MAX, BTreeMap::new());
    let mut slots: Vec<&String> = pools.keys().collect();
    for _ in 0..TRIES {
        rng.shuffle(&mut slots);
        let mut count: BTreeMap<&str, usize> = BTreeMap::new();
        for l in used {
            *count.entry(l).or_default() += 1;
        }
        let mut out = BTreeMap::new();
        let mut cost = 0;
        for &slot in &slots {
            let times = |l: &String| count.get(l.as_str()).copied().unwrap_or(0);
            let least = pools[slot].iter().map(times).min().unwrap_or(0);
            let free: Vec<&String> = pools[slot].iter().filter(|l| times(l) == least).collect();
            let lang = free[rng.usize(..free.len())];
            cost += least;
            *count.entry(lang).or_default() += 1;
            out.insert(slot.clone(), lang.clone());
        }
        if cost < best.0 {
            best = (cost, out);
        }
        if cost == 0 {
            break;
        }
    }
    best.1
}
