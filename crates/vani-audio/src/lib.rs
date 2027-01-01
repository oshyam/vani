//! Microphone capture. Audio stays in this crate until the dictation worker pulls 16 kHz mono frames.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, SyncSender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};
use thiserror::Error;

pub const TARGET_RATE: u32 = 16_000;
const CHANNEL_CAP: usize = 32;
const MAX_SAMPLES: usize = TARGET_RATE as usize * 60 * 10; // shortcut: 10 minute cap, raise if long dictation is needed

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("no microphone is available")]
    NoDevice,
    #[error("microphone permission was denied or the device could not be opened: {0}")]
    Open(String),
    #[error("unsupported microphone sample format")]
    Format,
    #[error("the recording exceeded the buffer limit")]
    Overflow,
}

#[derive(Clone, Debug, serde::Serialize)]
pub struct InputDevice {
    pub name: String,
    pub is_default: bool,
}

pub fn list_input_devices() -> Result<Vec<InputDevice>, AudioError> {
    let host = cpal::default_host();
    let default_name = host.default_input_device().and_then(|d| d.name().ok());
    let devices = host
        .input_devices()
        .map_err(|e| AudioError::Open(e.to_string()))?;
    let mut out = Vec::new();
    for device in devices {
        let name = device
            .name()
            .unwrap_or_else(|_| "Unknown microphone".into());
        out.push(InputDevice {
            is_default: default_name.as_ref() == Some(&name),
            name,
        });
    }
    if out.is_empty() {
        return Err(AudioError::NoDevice);
    }
    Ok(out)
}

pub struct Capture {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    rx: Receiver<Vec<f32>>,
}

impl Capture {
    pub fn start(device_name: Option<&str>) -> Result<Self, AudioError> {
        let (tx, rx) = mpsc::sync_channel(CHANNEL_CAP);
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        let device_name = device_name.map(str::to_owned);

        let thread = thread::Builder::new()
            .name("vani-audio".into())
            .spawn(move || run_capture(device_name, tx, ready_tx, stop_thread))
            .map_err(|e| AudioError::Open(e.to_string()))?;

        match ready_rx.recv() {
            Ok(Ok(())) => Ok(Self {
                stop,
                thread: Some(thread),
                rx,
            }),
            Ok(Err(err)) => {
                let _ = thread.join();
                Err(err)
            }
            Err(_) => {
                let _ = thread.join();
                Err(AudioError::Open(
                    "audio thread exited before starting".into(),
                ))
            }
        }
    }

    pub fn recv_timeout(&self, timeout: std::time::Duration) -> Option<Vec<f32>> {
        self.rx.recv_timeout(timeout).ok()
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run_capture(
    device_name: Option<String>,
    tx: SyncSender<Vec<f32>>,
    ready: SyncSender<Result<(), AudioError>>,
    stop: Arc<AtomicBool>,
) {
    match open_stream(device_name, tx) {
        Ok(stream) => {
            let _ = ready.send(Ok(()));
            while !stop.load(Ordering::SeqCst) {
                thread::sleep(std::time::Duration::from_millis(20));
            }
            drop(stream);
        }
        Err(err) => {
            let _ = ready.send(Err(err));
        }
    }
}

fn open_stream(
    device_name: Option<String>,
    tx: SyncSender<Vec<f32>>,
) -> Result<Stream, AudioError> {
    let host = cpal::default_host();
    let device = match device_name {
        Some(name) => host
            .input_devices()
            .map_err(|e| AudioError::Open(e.to_string()))?
            .find(|d| d.name().ok().as_deref() == Some(name.as_str()))
            .ok_or(AudioError::NoDevice)?,
        None => host.default_input_device().ok_or(AudioError::NoDevice)?,
    };
    let config = device
        .default_input_config()
        .map_err(|e| AudioError::Open(e.to_string()))?;
    let sample_rate = config.sample_rate().0;
    let channels = config.channels() as usize;
    let err_fn = |err| eprintln!("microphone stream error: {err}");

    let stream = match config.sample_format() {
        SampleFormat::F32 => device
            .build_input_stream(
                &config.into(),
                move |data: &[f32], _| push_frames(data, channels, sample_rate, &tx),
                err_fn,
                None,
            )
            .map_err(|e| AudioError::Open(e.to_string()))?,
        SampleFormat::I16 => device
            .build_input_stream(
                &config.into(),
                move |data: &[i16], _| {
                    let converted: Vec<f32> = data.iter().map(|s| *s as f32 / 32768.0).collect();
                    push_frames(&converted, channels, sample_rate, &tx);
                },
                err_fn,
                None,
            )
            .map_err(|e| AudioError::Open(e.to_string()))?,
        SampleFormat::U16 => device
            .build_input_stream(
                &config.into(),
                move |data: &[u16], _| {
                    let converted: Vec<f32> =
                        data.iter().map(|s| (*s as f32 / 32768.0) - 1.0).collect();
                    push_frames(&converted, channels, sample_rate, &tx);
                },
                err_fn,
                None,
            )
            .map_err(|e| AudioError::Open(e.to_string()))?,
        _ => return Err(AudioError::Format),
    };
    stream.play().map_err(|e| AudioError::Open(e.to_string()))?;
    Ok(stream)
}

fn push_frames(data: &[f32], channels: usize, sample_rate: u32, tx: &SyncSender<Vec<f32>>) {
    let mono = downmix(data, channels);
    let resampled = resample_linear(&mono, sample_rate, TARGET_RATE);
    if resampled.is_empty() {
        return;
    }
    let _ = tx.try_send(resampled);
}

pub fn downmix(data: &[f32], channels: usize) -> Vec<f32> {
    if channels <= 1 {
        return data.to_vec();
    }
    data.chunks(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect()
}

pub fn resample_linear(input: &[f32], from: u32, to: u32) -> Vec<f32> {
    if input.is_empty() || from == 0 {
        return Vec::new();
    }
    if from == to {
        return input.to_vec();
    }
    let out_len = ((input.len() as u64) * (to as u64) / (from as u64)) as usize;
    if out_len == 0 {
        return Vec::new();
    }
    let ratio = from as f32 / to as f32;
    (0..out_len)
        .map(|i| {
            let src = i as f32 * ratio;
            let i0 = src.floor() as usize;
            let i1 = (i0 + 1).min(input.len() - 1);
            let frac = src - i0 as f32;
            input[i0] * (1.0 - frac) + input[i1] * frac
        })
        .collect()
}

pub fn append_bounded(dst: &mut Vec<f32>, chunk: &[f32]) -> Result<(), AudioError> {
    if dst.len() + chunk.len() > MAX_SAMPLES {
        return Err(AudioError::Overflow);
    }
    dst.extend_from_slice(chunk);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downmix_averages_stereo() {
        let stereo = [1.0, -1.0, 0.5, 0.5];
        assert_eq!(downmix(&stereo, 2), vec![0.0, 0.5]);
    }

    #[test]
    fn resample_halves_length() {
        let input: Vec<f32> = (0..32).map(|i| i as f32).collect();
        let out = resample_linear(&input, 32_000, 16_000);
        assert_eq!(out.len(), 16);
    }
}
