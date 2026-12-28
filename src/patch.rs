//! Lector y escritor de los patches del juego (solo lo que traen los mods).
//!
//! Un patch son dos archivos: la tabla (`.patch_N`), con una fila de 80 bytes
//! por entrada más un bloque de datos por entrada, y el audio
//! (`.patch_N.stream`). Los bancos y sus dependencias viajan enteros en la
//! tabla, así que acá se copian tal cual, sin interpretarlos.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::Problem;

const MAGIC: u32 = 0xF000_0011;
const STREAM: u64 = 5785811756662211598;
const BANK: u64 = 6006249203084351385;
const DEP: u64 = 12624162998411505776;
/// Orden de los tipos dentro del archivo.
const TYPES: [u64; 3] = [STREAM, BANK, DEP];

const UNK4: [u8; 56] = {
    let mut u = [0u8; 56];
    let head = [
        0xCE, 0x09, 0xF5, 0xF4, 0, 0, 0, 0, 0x0C, 0x72, 0x9F, 0x9E, 0x88, 0x72, 0xB8, 0xBD, 0x00,
        0xA0, 0x6B, 0x02, 0, 0, 0, 0, 0x00, 0x79, 0x51,
    ];
    let mut i = 0;
    while i < head.len() {
        u[i] = head[i];
        i += 1;
    }
    u
};

struct Entry {
    id: u64,
    kind: u64,
    /// Bloque de la entrada en la tabla.
    data: Vec<u8>,
    /// Qué archivo de audio, desde dónde y cuánto (vacío si no es audio).
    source: usize,
    offset: u64,
    size: u32,
}

fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

fn parse(toc: &[u8], source: usize) -> Option<Vec<Entry>> {
    if u32_at(toc, 0)? != MAGIC {
        return None;
    }
    let types = u32_at(toc, 4)? as usize;
    let files = u32_at(toc, 8)? as usize;
    let start = 72 + 32 * types;
    toc.get(..start.checked_add(files.checked_mul(80)?)?)?;
    (0..files)
        .map(|n| {
            let at = start + 80 * n;
            let from = u64_at(toc, at + 16)? as usize;
            let len = u32_at(toc, at + 56)? as usize;
            Some(Entry {
                id: u64_at(toc, at)?,
                kind: u64_at(toc, at + 8)?,
                data: toc.get(from..from.checked_add(len)?)?.to_vec(),
                source,
                offset: u64_at(toc, at + 24)?,
                size: u32_at(toc, at + 60)?,
            })
        })
        .collect()
}

pub fn stream_path(patch: &Path) -> PathBuf {
    let mut s = patch.as_os_str().to_owned();
    s.push(".stream");
    s.into()
}

/// El audio de un patch: id, dónde empieza y cuánto mide en su `.stream`.
pub fn audio(patch: &Path) -> Result<Vec<(u64, u64, u32)>> {
    let toc = std::fs::read(patch).ok().and_then(|toc| parse(&toc, 0));
    let entries = toc.ok_or_else(|| Problem::BrokenMod(patch.to_path_buf()))?;
    Ok(entries.iter().filter(|e| e.kind == STREAM).map(|e| (e.id, e.offset, e.size)).collect())
}

fn pad16(len: usize) -> usize {
    len.div_ceil(16) * 16 - len
}

/// Junta varios patches en uno. Si dos traen el mismo id gana el último, igual
/// que en la cadena de patches del juego. El audio repetido se guarda una vez.
pub fn merge(sources: &[PathBuf], toc_out: &Path, stream_out: &Path) -> Result<()> {
    let mut entries: Vec<Entry> = Vec::new();
    let mut index: HashMap<(u64, u64), usize> = HashMap::new();
    let mut streams = Vec::new();
    for (n, path) in sources.iter().enumerate() {
        let broken = || Problem::BrokenMod(path.clone());
        let toc = std::fs::read(path).map_err(|_| broken())?;
        for e in parse(&toc, n).ok_or_else(broken)? {
            if !TYPES.contains(&e.kind) {
                continue;
            }
            match index.get(&(e.kind, e.id)) {
                Some(&i) => entries[i] = e,
                None => {
                    index.insert((e.kind, e.id), entries.len());
                    entries.push(e);
                }
            }
        }
        streams.push(File::open(stream_path(path)).map_err(|_| broken())?);
    }
    if entries.is_empty() {
        return Err(Problem::NothingToDraw.into());
    }
    entries.sort_by_key(|e| TYPES.iter().position(|t| *t == e.kind)); // estable

    // Audio: cada blob distinto una sola vez. La primera tabla evita releer lo
    // que el propio mod ya compartía; la segunda junta copias entre archivos.
    let mut out = BufWriter::with_capacity(1 << 20, File::create(stream_out)?);
    let mut cursor = 0u64;
    let mut by_place: HashMap<(usize, u64, u32), u64> = HashMap::new();
    let mut by_hash: HashMap<blake3::Hash, u64> = HashMap::new();
    let mut offsets = Vec::with_capacity(entries.len());
    let mut buf = Vec::new();
    for e in &entries {
        if e.kind != STREAM {
            offsets.push(cursor);
            continue;
        }
        let place = (e.source, e.offset, e.size);
        if let Some(&at) = by_place.get(&place) {
            offsets.push(at);
            continue;
        }
        buf.clear();
        let file = &mut streams[e.source];
        file.seek(SeekFrom::Start(e.offset))?;
        file.take(e.size as u64).read_to_end(&mut buf)?;
        if buf.len() != e.size as usize {
            return Err(Problem::BrokenMod(stream_path(&sources[e.source])).into());
        }
        buf.resize(buf.len() + pad16(buf.len()), 0);
        let at = *by_hash.entry(blake3::hash(&buf)).or_insert(cursor);
        if at == cursor {
            out.write_all(&buf)?;
            cursor += buf.len() as u64;
        }
        by_place.insert(place, at);
        offsets.push(at);
    }
    out.flush().context("audio")?;

    // Tabla.
    let counts = TYPES.map(|t| entries.iter().filter(|e| e.kind == t).count());
    let types = counts.iter().filter(|c| **c > 0).count();
    let mut toc = Vec::new();
    for v in [MAGIC, types as u32, entries.len() as u32, 0] {
        toc.extend(v.to_le_bytes());
    }
    toc.extend(UNK4);
    for (t, count) in TYPES.iter().zip(counts).filter(|(_, c)| *c > 0) {
        for v in [0, *t, count as u64] {
            toc.extend(v.to_le_bytes());
        }
        toc.extend(16u32.to_le_bytes());
        toc.extend(64u32.to_le_bytes());
    }
    let mut data_at = (toc.len() + 80 * entries.len() + 8) as u64;
    for (i, (e, at)) in entries.iter().zip(&offsets).enumerate() {
        for v in [e.id, e.kind, data_at, *at, 0, 0, 0] {
            toc.extend(v.to_le_bytes());
        }
        for v in [e.data.len() as u32, e.size, 0, 16, 64, i as u32] {
            toc.extend(v.to_le_bytes());
        }
        data_at += (e.data.len() + pad16(e.data.len())) as u64;
    }
    toc.extend([0; 8]);
    for e in &entries {
        toc.extend(&e.data);
        toc.resize(toc.len() + pad16(e.data.len()), 0);
    }
    // El juego exige al menos 256 bytes por entrada.
    toc.resize(toc.len().max(entries.len() * 256), 0);
    std::fs::write(toc_out, toc)?;
    Ok(())
}
