//! Pure sample generation and WAV encoding.

use crate::tuning::{SAMPLE_RATE, TONE_HZ, TONE_SECS};

/// Encode 16-bit mono PCM as a canonical 44-byte-header WAV file.
pub fn wav_mono16(samples: &[i16], rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * 2).to_le_bytes()); // byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// A sine with a short linear fade at both ends so it does not click.
pub fn test_tone() -> Vec<u8> {
    let n = (SAMPLE_RATE as f32 * TONE_SECS) as usize;
    let fade = (SAMPLE_RATE as f32 * 0.02) as usize;
    let samples: Vec<i16> = (0..n)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let env = (i.min(n - 1 - i) as f32 / fade as f32).min(1.0);
            ((std::f32::consts::TAU * TONE_HZ * t).sin() * env * 0.4 * i16::MAX as f32) as i16
        })
        .collect();
    wav_mono16(&samples, SAMPLE_RATE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_sizes_match_sample_count() {
        let wav = wav_mono16(&[0, 1, -1, 7], 8000);
        let u32_at = |o: usize| u32::from_le_bytes(wav[o..o + 4].try_into().unwrap());
        assert_eq!(wav.len(), 44 + 8);
        assert_eq!(u32_at(4) as usize, wav.len() - 8);
        assert_eq!(u32_at(40), 8);
    }

    #[test]
    fn tone_is_well_formed() {
        let wav = test_tone();
        let n = (SAMPLE_RATE as f32 * TONE_SECS) as usize;
        assert_eq!(wav.len(), 44 + 2 * n);
    }
}
