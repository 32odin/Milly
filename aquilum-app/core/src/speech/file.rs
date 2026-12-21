//! Local audio-file transcription on top of the installed speech models (E9).
//!
//! Audio files are decoded in memory; the source file is never modified.

use std::path::Path;

use super::Tier;

pub const TARGET_RATE: u32 = 16_000;

#[derive(Clone, Debug, PartialEq)]
pub struct Wav {
    /// Mono samples resampled to [`TARGET_RATE`].
    pub samples: Vec<f32>,
    pub source_rate: u32,
    pub duration_ms: u64,
}

fn u16_at(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// Decode a PCM (16-bit, mono or stereo) RIFF/WAVE file into 16 kHz mono
/// samples suitable for the local offline speech recognizer.
pub fn decode_wav(bytes: &[u8]) -> Result<Wav, String> {
    if bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("not a RIFF/WAVE audio file".into());
    }
    let mut format: Option<(u16, u16, u32, u16)> = None;
    let mut data: Option<&[u8]> = None;
    let mut at = 12usize;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32_at(bytes, at + 4).unwrap_or(0) as usize;
        let start = at + 8;
        let end = start.saturating_add(size).min(bytes.len());
        match id {
            b"fmt " => {
                let body = &bytes[start..end];
                if body.len() < 16 {
                    return Err("WAV fmt chunk is too short".into());
                }
                let kind = u16_at(body, 0).unwrap_or(0);
                let channels = u16_at(body, 2).unwrap_or(0);
                let rate = u32_at(body, 4).unwrap_or(0);
                let bits = u16_at(body, 14).unwrap_or(0);
                format = Some((kind, channels, rate, bits));
            }
            b"data" => data = Some(&bytes[start..end]),
            _ => {}
        }
        at = end + (size & 1);
    }
    let (kind, channels, rate, bits) = format.ok_or("WAV file has no fmt chunk")?;
    if kind != 1 || bits != 16 {
        return Err("only 16-bit PCM WAV audio is supported".into());
    }
    if channels == 0 || channels > 2 {
        return Err("only mono or stereo WAV audio is supported".into());
    }
    if rate < 4_000 || rate > 192_000 {
        return Err(format!("unsupported WAV sample rate: {rate}"));
    }
    let data = data.ok_or("WAV file has no data chunk")?;
    let frame = 2 * usize::from(channels);
    let mut mono = Vec::with_capacity(data.len() / frame);
    for samples in data.chunks_exact(frame) {
        let mut sum = 0.0_f32;
        for channel in 0..usize::from(channels) {
            let sample = i16::from_le_bytes([samples[channel * 2], samples[channel * 2 + 1]]);
            sum += f32::from(sample) / 32768.0;
        }
        mono.push(sum / f32::from(channels));
    }
    let samples = resample(&mono, rate, TARGET_RATE);
    let duration_ms = (samples.len() as u64 * 1000) / u64::from(TARGET_RATE);
    Ok(Wav {
        samples,
        source_rate: rate,
        duration_ms,
    })
}

fn resample(input: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || input.is_empty() {
        return input.to_vec();
    }
    let ratio = f64::from(from) / f64::from(to);
    let length = ((input.len() as f64) / ratio).floor() as usize;
    let mut out = Vec::with_capacity(length);
    for index in 0..length {
        let position = index as f64 * ratio;
        let left = position.floor() as usize;
        let fraction = (position - left as f64) as f32;
        let first = input.get(left).copied().unwrap_or(0.0);
        let second = input.get(left + 1).copied().unwrap_or(first);
        out.push(first + (second - first) * fraction);
    }
    out
}

/// True when the local dictation models are ready for offline transcription.
pub fn ready(root: &Path) -> bool {
    super::supported()
        && (matches!(super::installed(root, false), Some(Tier::Accurate))
            || matches!(super::installed(root, true), Some(Tier::Accurate)))
}

fn unavailable() -> String {
    "local transcription requires the Accurate dictation model; open Settings -> Dictation and download the Accurate tier".into()
}

/// Transcribe 16 kHz mono samples with the installed local accurate model.
pub fn transcribe_samples(root: &Path, samples: &[f32]) -> Result<String, String> {
    if !super::supported() {
        return Err("local speech engine is not available on this platform".into());
    }
    if !ready(root) {
        return Err(unavailable());
    }
    let engine =
        super::engine::Engine::load(root).map_err(|error| format!("speech engine: {error}"))?;
    let threads = crate::threads::count(crate::threads::Work::Burst);
    let open = engine
        .fine(root, TARGET_RATE as i32, threads)
        .ok_or_else(unavailable)?;
    let fine = open().ok_or_else(unavailable)?;
    let text = fine.transcribe(samples).trim().to_owned();
    if text.is_empty() {
        return Err("no speech was recognised in the audio".into());
    }
    Ok(text)
}

/// Transcribe a WAV file in memory without modifying the source file.
pub fn transcribe_wav(root: &Path, path: &Path) -> Result<(String, Wav), String> {
    let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    let wav = decode_wav(&bytes)?;
    let text = transcribe_samples(root, &wav.samples)?;
    Ok((text, wav))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav_pcm(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
        let bytes = samples.len() * 2;
        let mut out = Vec::new();
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + bytes as u32).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&channels.to_le_bytes());
        out.extend_from_slice(&rate.to_le_bytes());
        out.extend_from_slice(&(rate * 2 * u32::from(channels)).to_le_bytes());
        out.extend_from_slice(&(2 * channels).to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&(bytes as u32).to_le_bytes());
        for sample in samples {
            out.extend_from_slice(&sample.to_le_bytes());
        }
        out
    }

    #[test]
    fn wav_decoder_mixes_channels_resamples_and_rejects_other_formats() {
        let mono = decode_wav(&wav_pcm(16_000, 1, &[0, 16_384, -16_384])).unwrap();
        assert_eq!(mono.source_rate, 16_000);
        assert_eq!(mono.samples.len(), 3);
        assert!((mono.samples[1] - 0.5).abs() < 1e-4);
        let stereo = decode_wav(&wav_pcm(16_000, 2, &[16_384, 0, -16_384, 0])).unwrap();
        assert!((stereo.samples[0] - 0.25).abs() < 1e-4);
        assert!((stereo.samples[1] + 0.25).abs() < 1e-4);
        let resampled = decode_wav(&wav_pcm(8_000, 1, &[0; 800])).unwrap();
        assert_eq!(resampled.samples.len(), 1_600);
        assert!(resampled.duration_ms >= 90 && resampled.duration_ms <= 110);
        assert!(decode_wav(b"not a wav").is_err());
        let mut bad = wav_pcm(16_000, 1, &[0]);
        bad[20..22].copy_from_slice(&3u16.to_le_bytes());
        assert!(decode_wav(&bad).is_err());
    }

    #[test]
    fn missing_dictation_model_gives_an_explicit_hint() {
        let dir = tempfile::tempdir().unwrap();
        let error = transcribe_samples(dir.path(), &[0.0; 100]).unwrap_err();
        assert!(
            error.contains("Accurate dictation model") || error.contains("not available"),
            "{error}"
        );
    }
}
