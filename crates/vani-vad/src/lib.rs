//! Level metering for the notch waveform.
//!
//! TinyASR already runs Silero VAD during recognition, so this crate does not
//! load a second VAD model.

const SPEECH_LEVEL: f32 = 0.02;
const SILENCE_STOP_MS: u64 = 1200;

/// Stops an auto dictation session after speech followed by a short silence.
#[derive(Default)]
pub struct AutoStop {
    heard_speech: bool,
    silent_ms: u64,
}

impl AutoStop {
    pub fn observe(&mut self, level: f32, elapsed_ms: u64) -> bool {
        if level >= SPEECH_LEVEL {
            self.heard_speech = true;
            self.silent_ms = 0;
            return false;
        }
        if !self.heard_speech {
            return false;
        }
        self.silent_ms = self.silent_ms.saturating_add(elapsed_ms);
        self.silent_ms >= SILENCE_STOP_MS
    }
}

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

    #[test]
    fn auto_stop_waits_for_speech_then_silence() {
        let mut stop = AutoStop::default();
        assert!(!stop.observe(0.0, 800));
        assert!(!stop.observe(0.2, 200));
        assert!(!stop.observe(0.0, 600));
        assert!(stop.observe(0.0, 600));
    }
}
