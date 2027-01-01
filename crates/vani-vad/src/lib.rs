//! Level metering for the notch waveform.
//!
//! TinyASR already runs Silero VAD during recognition, so this crate does not
//! load a second VAD model.

/// Root-mean-square level of mono PCM in `[-1, 1]`, clamped to `[0, 1]`.
pub fn rms_level(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum: f32 = samples.iter().map(|s| s * s).sum();
    (sum / samples.len() as f32).sqrt().clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_is_zero() {
        assert_eq!(rms_level(&[0.0; 16]), 0.0);
        assert_eq!(rms_level(&[]), 0.0);
    }

    #[test]
    fn full_scale_is_one() {
        assert!((rms_level(&[1.0, -1.0, 1.0, -1.0]) - 1.0).abs() < f32::EPSILON);
    }
}
