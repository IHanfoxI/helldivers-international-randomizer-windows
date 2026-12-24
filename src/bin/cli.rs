//! Versión de consola, para probar o automatizar.
//!
//! randomizer-cli --game RUTA --mod RUTA [--mod RUTA...] [--exclude jp,cn] [--mix] [--seed N]
//! randomizer-cli --game RUTA --undo
//! randomizer-cli --merge SALIDA patch_0 [patch_0...]   (solo juntar patches)

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use anyhow::{bail, Context, Result};
use hdi_core::{detect, ledger, mods, patch, randomize, Options, KINDS};

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let mut game = None;
    let mut dirs = BTreeMap::new();
    let mut opts = Options { avoid_repeat: true, ..Default::default() };
    let mut rng = fastrand::Rng::new();
    let mut undo = false;
    while let Some(arg) = args.next() {
        let mut value = || args.next().with_context(|| format!("falta el valor de {arg}"));
        match arg.as_str() {
            "--game" => game = Some(PathBuf::from(value()?)),
            "--mod" => {
                let dir = PathBuf::from(value()?);
                let found = mods::find_in(&dir, 2);
                if found.is_empty() {
                    bail!("no hay ningún mod Helldivers International en {}", dir.display());
                }
                dirs.extend(found);
            }
            "--exclude" => {
                let langs: BTreeSet<String> = value()?.split(',').map(String::from).collect();
                opts.excluded = KINDS.map(|k| (k, langs.clone())).into();
            }
            "--seed" => rng = fastrand::Rng::with_seed(value()?.parse()?),
            "--mix" => opts.mix = true,
            "--undo" => undo = true,
            "--merge" => {
                let out = PathBuf::from(value()?);
                let sources: Vec<PathBuf> = args.map(PathBuf::from).collect();
                return patch::merge(&sources, &out, &patch::stream_path(&out));
            }
            _ => bail!("opción desconocida: {arg}"),
        }
    }
    let game = game.or_else(detect::find_game).context("no encontré el juego, usa --game")?;
    if undo {
        return ledger::undo(&game);
    }
    if dirs.is_empty() {
        dirs = detect::find_mods();
    }
    for (kind, picks) in randomize(&game, &dirs, &opts, &mut rng)? {
        println!("[{}]", kind.key());
        for (slot, p) in picks {
            println!("  {slot:18} <- {} {}", p.voice.unwrap_or_default(), p.lang);
        }
    }
    Ok(())
}
