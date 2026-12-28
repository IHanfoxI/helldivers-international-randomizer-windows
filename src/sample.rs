//! Muestras de voz: saca del mod una frase de cada personaje y la deja como
//! WAV, que es lo que toca cualquier sistema.

use std::fs::File;
use std::io::{Cursor, Read, Seek, SeekFrom};
use std::path::Path;

use anyhow::{Context, Result};
use lewton::inside_ogg::OggStreamReader;
use ww2ogg::{CodebookLibrary, WwiseRiffVorbis};

use crate::{patch, Problem};

/// Frase de muestra de cada ranura. Son dos ids de la MISMA frase, en los
/// paquetes de dos idiomas del juego: el patch de un idioma no trae los ids de
/// su propio paquete, así que con uno solo faltaría justo en ese idioma.
const LINES: [(&str, [u64; 2]); 22] = [
    // Burn in the fires of democracy!
    ("male1", [53206993722447495, 14817668312277496502]),
    // You will never destroy our way of life!
    ("purist", [7378654607800801234, 17526728451849968695]),
    // How do you like the taste of freedom?
    ("female1", [1826394923053038660, 1625584556534576933]),
    // You will never destroy our way of life!
    ("female2", [10571278149411539639, 13273181557840469392]),
    // Eagle One, ready to unleash liberty on your command.
    ("eagle", [11082618528817533084, 5168241789331758833]),
    // This is Pelican One, preparing for touchdown.
    ("pelican", [14070824327510316146, 6262265497110918702]),
    // Buzzard One is ready to light up the skies.
    ("buzzard", [11929601807268812880, 178029905294691153]),
    // Alcubierre Drive calibration complete.
    ("shipcomputer", [4444603142289729364, 62195534405480926]),
    // Request approved. Deploying reinforcements.
    ("control", [15737778410194472077, 11589256281674689324]),
    // The Galactic War waits for no one.
    ("democracy", [18313665510140754861, 8632919313868234289]),
    // Welcome aboard, Helldiver.
    ("shipmaster", [9368552871349310525, 9691842247481329337]),
    // Ship's in top shape, Helldiver.
    ("engineer", [1395767998818633454, 8628639521019410536]),
    // Take up the coordinates! Make Super Earth proud!
    ("seaf_leader_m", [8134311137970099242, 11384115308956414627]),
    // Looks like we're taking the fight to them.
    ("seaf_leader_f", [1603622196544315026, 11389161075110062651]),
    // Take this ground for all citizens!
    ("seaf_medic_m", [9869087300844953175, 9378224898900402924]),
    // We gotta stop the bleeding!
    ("seaf_medic_f", [3119523173550137560, 6449588240803536531]),
    // Another proud day for Super Earth!
    ("seaf_specialist_m", [13258839791257628236, 10384977561218860359]),
    // We claim this land in the name of democracy.
    ("seaf_specialist_f", [10877047722878181405, 10916599175097142282]),
    // Death won't win today!
    ("seaf_trooper_m", [10284703273171465446, 3725439182214346145]),
    // We are democracy! We are unstoppable!
    ("seaf_trooper_f", [17561454446995615252, 5664168212836513376]),
    // Breathe easy, citizen.
    ("civilian_m", [12399744778379060817, 8058970440526305701]),
    // It's the Helldivers! We're saved!
    ("civilian_f", [10119650075115695707, 203560852333575395]),
];

/// Tamaño al que se parece una frase corta, por si el juego cambió los ids.
const TYPICAL: u32 = 24_000;

/// WAV de una frase del patch `path`, que llena la ranura `slot`.
pub fn wav(path: &Path, slot: &str) -> Result<Vec<u8>> {
    decode(&line(path, slot)?)
}

fn line(path: &Path, slot: &str) -> Result<Vec<u8>> {
    let broken = || Problem::BrokenMod(path.to_path_buf());
    let audio = patch::audio(path)?;
    let wanted = LINES.iter().find(|(s, _)| *s == slot).map_or([0; 2], |(_, ids)| *ids);
    let (_, offset, size) = wanted
        .iter()
        .find_map(|id| audio.iter().find(|a| a.0 == *id))
        .or_else(|| audio.iter().min_by_key(|a| a.2.abs_diff(TYPICAL)))
        .ok_or_else(broken)?;
    let mut file = File::open(patch::stream_path(path)).map_err(|_| broken())?;
    let mut wem = vec![0; *size as usize];
    file.seek(SeekFrom::Start(*offset))?;
    file.read_exact(&mut wem).map_err(|_| broken())?;
    Ok(wem)
}

/// El audio del juego es Vorbis con las cabeceras recortadas por Wwise: se le
/// devuelven y se decodifica.
pub fn decode(wem: &[u8]) -> Result<Vec<u8>> {
    let mut ogg = Vec::new();
    WwiseRiffVorbis::new(Cursor::new(wem), CodebookLibrary::aotuv_codebooks()?)?
        .generate_ogg(&mut ogg)?;
    let mut reader = OggStreamReader::new(Cursor::new(ogg)).context("vorbis")?;
    let mut pcm = Vec::new();
    while let Some(packet) = reader.read_dec_packet_itl().context("vorbis")? {
        pcm.extend(packet.into_iter().flat_map(i16::to_le_bytes));
    }
    Ok(to_wav(&pcm, reader.ident_hdr.audio_channels.into(), reader.ident_hdr.audio_sample_rate))
}

fn to_wav(pcm: &[u8], channels: u16, rate: u32) -> Vec<u8> {
    let mut wav = Vec::with_capacity(44 + pcm.len());
    wav.extend(b"RIFF");
    wav.extend((36 + pcm.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    for v in [1, channels] {
        wav.extend(v.to_le_bytes());
    }
    for v in [rate, rate * u32::from(channels) * 2] {
        wav.extend(v.to_le_bytes());
    }
    for v in [channels * 2, 16] {
        wav.extend(v.to_le_bytes());
    }
    wav.extend(b"data");
    wav.extend((pcm.len() as u32).to_le_bytes());
    wav.extend(pcm);
    wav
}

/// Cuánto dura un WAV de los que hace `wav`, en segundos.
pub fn seconds(wav: &[u8]) -> f64 {
    let per_second = u32::from_le_bytes(wav[28..32].try_into().unwrap());
    (wav.len() - 44) as f64 / f64::from(per_second)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Patch con una entrada de audio por id; cada audio es su propio id.
    fn patch(dir: &Path, items: &[(u64, usize)]) -> std::path::PathBuf {
        let (mut toc, mut stream) = (Vec::new(), Vec::new());
        for v in [0xF000_0011u32, 0, items.len() as u32] {
            toc.extend(v.to_le_bytes());
        }
        toc.resize(72, 0);
        for (id, size) in items {
            for v in [*id, 5785811756662211598, 0, stream.len() as u64, 0, 0, 0] {
                toc.extend(v.to_le_bytes());
            }
            for v in [0, *size as u32, 0, 0, 0, 0] {
                toc.extend(v.to_le_bytes());
            }
            stream.extend(id.to_le_bytes());
            stream.resize(stream.len() - 8 + size, 0);
        }
        let path = dir.join("patch_0");
        std::fs::write(&path, toc).unwrap();
        std::fs::write(patch::stream_path(&path), stream).unwrap();
        path
    }

    #[test]
    fn finds_the_line_in_any_language() {
        let tmp = tempfile::tempdir().unwrap();
        let [a, b] = LINES[0].1;
        let said = |items: &[(u64, usize)]| {
            let wem = line(&patch(tmp.path(), items), LINES[0].0).unwrap();
            u64::from_le_bytes(wem[..8].try_into().unwrap())
        };
        assert_eq!(said(&[(7, 24_000), (a, 50), (b, 50)]), a);
        // el patch del idioma al que pertenece el primer id no lo trae
        assert_eq!(said(&[(7, 24_000), (b, 50)]), b);
        // ids que ya no existen: una frase de largo normal, no un quejido
        assert_eq!(said(&[(7, 900), (8, 20_000), (9, 300_000)]), 8);
    }

    #[test]
    fn a_cut_file_is_a_broken_mod() {
        let tmp = tempfile::tempdir().unwrap();
        let path = patch(tmp.path(), &[(1, 100)]);
        std::fs::write(patch::stream_path(&path), b"corto").unwrap();
        let e = wav(&path, "eagle").unwrap_err();
        assert!(matches!(e.downcast_ref(), Some(Problem::BrokenMod(_))));
    }

    #[test]
    fn wav_header_gives_the_length() {
        let wav = to_wav(&[0; 96_000], 1, 48_000);
        assert_eq!((wav.len(), seconds(&wav)), (96_044, 1.0));
    }
}
