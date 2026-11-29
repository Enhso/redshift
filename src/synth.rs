//! Pure sample generation and WAV encoding.

#[allow(dead_code)] // used from M3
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
}
