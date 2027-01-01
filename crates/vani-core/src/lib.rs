//! Dictation lifecycle: capture, recognise, clean, insert, persist.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::Serialize;
use thiserror::Error;
use vani_asr::{
    download_and_unpack, fetch_text, language_choices, library_version, models_ready,
    parse_catalog, resolve, sha256_file, unpacked_name, write_sidecar, AsrEngine, ResolvedModel,
    TinyAsrEngine, MODELS_JSON_URL,
};
use vani_audio::{append_bounded, Capture};
use vani_platform::{insert_text, models_dir, InsertResult};
use vani_storage::{
    clean_transcript, ActivationMode, CleanupMode, InsertionMode, Settings, Store, Transcript,
};
use vani_vad::{rms_level, AutoStop};

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("dictation cancelled")]
    Cancelled,
    #[error("{0}")]
    Message(String),
}

impl From<vani_audio::AudioError> for CoreError {
    fn from(value: vani_audio::AudioError) -> Self {
        Self::Message(value.to_string())
    }
}
impl From<vani_asr::AsrError> for CoreError {
    fn from(value: vani_asr::AsrError) -> Self {
        Self::Message(value.to_string())
    }
}
impl From<vani_storage::StorageError> for CoreError {
    fn from(value: vani_storage::StorageError) -> Self {
        Self::Message(value.to_string())
    }
}
impl From<vani_platform::PlatformError> for CoreError {
    fn from(value: vani_platform::PlatformError) -> Self {
        Self::Message(value.to_string())
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub model_ready: bool,
    pub loaded: bool,
    pub language: String,
    pub library_version: u32,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DictationResult {
    pub raw_text: String,
    pub final_text: String,
    pub language: String,
    pub duration_ms: i64,
    pub insert: InsertResult,
}

#[derive(Clone, Debug, Serialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum CoreEvent {
    SessionStarting {
        notch: vani_storage::NotchSettings,
    },
    DictationCancelled,
    AudioStarted,
    AudioLevel {
        level: f32,
        elapsed_ms: u64,
    },
    TranscriptPartial {
        text: String,
    },
    EngineProcessing,
    TranscriptFinal {
        text: String,
    },
    EngineError {
        message: String,
    },
    ModelDownloadProgress {
        file: String,
        downloaded: u64,
        total: Option<u64>,
    },
    ModelVerifying,
}

pub struct AppCore {
    store: Mutex<Store>,
    engine: Mutex<Arc<TinyAsrEngine>>,
    models_dir: PathBuf,
    recording: AtomicBool,
    cancel: AtomicBool,
}

impl AppCore {
    pub fn open(db_path: PathBuf, models_dir: PathBuf) -> Result<Self, CoreError> {
        std::fs::create_dir_all(&models_dir).map_err(|e| CoreError::Message(e.to_string()))?;
        Ok(Self {
            store: Mutex::new(Store::open(&db_path)?),
            engine: Mutex::new(Arc::new(TinyAsrEngine::new())),
            models_dir,
            recording: AtomicBool::new(false),
            cancel: AtomicBool::new(false),
        })
    }

    pub fn settings(&self) -> Result<Settings, CoreError> {
        Ok(self.store.lock().unwrap().load_settings()?)
    }

    pub fn save_settings(&self, settings: Settings) -> Result<Settings, CoreError> {
        let store = self.store.lock().unwrap();
        store.save_settings(&settings)?;
        store.apply_retention(settings.history_retention_days)?;
        Ok(settings)
    }

    pub fn history(&self, query: Option<&str>) -> Result<Vec<Transcript>, CoreError> {
        Ok(self.store.lock().unwrap().list_transcripts(query)?)
    }

    pub fn update_transcript(&self, id: i64, text: &str) -> Result<(), CoreError> {
        if text.trim().is_empty() {
            return Err(CoreError::Message("transcript text cannot be empty".into()));
        }
        Ok(self.store.lock().unwrap().update_transcript(id, text)?)
    }

    pub fn delete_transcript(&self, id: i64) -> Result<(), CoreError> {
        Ok(self.store.lock().unwrap().delete_transcript(id)?)
    }

    pub fn delete_all_transcripts(&self) -> Result<(), CoreError> {
        Ok(self.store.lock().unwrap().delete_all_transcripts()?)
    }

    pub fn engine_status(&self) -> Result<EngineStatus, CoreError> {
        let settings = self.settings()?;
        let asr_file = self.asr_file_for(&settings.language).ok();
        let ready = asr_file
            .as_ref()
            .map(|f| models_ready(&self.models_dir, f))
            .unwrap_or(false);
        let loaded = self.engine.lock().unwrap().is_loaded();
        Ok(EngineStatus {
            model_ready: ready,
            loaded,
            language: settings.language,
            library_version: library_version(),
            message: if ready {
                None
            } else {
                Some("Download the TinyASR model to dictate offline.".into())
            },
        })
    }

    pub async fn catalog(&self) -> Result<Vec<ResolvedModel>, CoreError> {
        let json = fetch_text(MODELS_JSON_URL).await?;
        let entries = parse_catalog(&json)?;
        Ok(language_choices(&resolve(&entries, library_version())))
    }

    pub fn installed_models(&self) -> Result<Vec<String>, CoreError> {
        let mut names = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&self.models_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".tzf")
                    || name.ends_with(".onnx")
                    || name.ends_with(".bin")
                    || name.ends_with(".tpar")
                {
                    names.push(name);
                }
            }
        }
        names.sort();
        Ok(names)
    }

    pub async fn download_language<F>(
        &self,
        language: &str,
        mut progress: F,
    ) -> Result<(), CoreError>
    where
        F: FnMut(CoreEvent) + Send,
    {
        let json = fetch_text(MODELS_JSON_URL).await?;
        std::fs::write(self.models_dir.join("models.json"), &json)
            .map_err(|e| CoreError::Message(e.to_string()))?;
        let resolved = resolve(&parse_catalog(&json)?, library_version());
        let wanted = [
            language.to_string(),
            "silero-vad".into(),
            "tinylid".into(),
            "tinypar".into(),
        ];
        for code in wanted {
            let key = vani_asr::normalize_code(&code);
            let model = resolved
                .iter()
                .find(|m| m.code == key)
                .cloned()
                .or_else(|| {
                    resolved
                        .iter()
                        .find(|m| m.code.split('-').next() == key.split('-').next())
                        .cloned()
                })
                .ok_or_else(|| {
                    CoreError::Message(format!("no TinyASR file is available for {code}"))
                })?;
            let dest_name = unpacked_name(&model.file_name);
            let dest = self.models_dir.join(&dest_name);
            if dest.is_file() {
                continue;
            }
            let mut last_update = Instant::now();
            progress(CoreEvent::ModelDownloadProgress {
                file: model.file_name.clone(),
                downloaded: 0,
                total: None,
            });
            download_and_unpack(&model.url, &self.models_dir, |downloaded, total| {
                if Some(downloaded) != total && last_update.elapsed().as_millis() < 80 {
                    return;
                }
                last_update = Instant::now();
                progress(CoreEvent::ModelDownloadProgress {
                    file: model.file_name.clone(),
                    downloaded,
                    total,
                });
            })
            .await?;
            progress(CoreEvent::ModelVerifying);
            let sha = sha256_file(&self.models_dir.join(unpacked_name(&model.file_name)))?;
            write_sidecar(
                &self.models_dir.join(unpacked_name(&model.file_name)),
                &model.url,
                model.version,
                &sha,
            )?;
        }
        self.activate_language(language)?;
        let mut settings = self.settings()?;
        settings.language = language.to_owned();
        self.save_settings(settings)?;
        Ok(())
    }

    pub fn activate_language(&self, language: &str) -> Result<(), CoreError> {
        let asr = self.models_dir.join(self.asr_file_for(language)?);
        let vad = self.models_dir.join("silero_vad.onnx");
        let para = self.models_dir.join("tinypar.tpar");
        let lid = self.models_dir.join("tinylid.bin");
        if !asr.is_file() || !vad.is_file() {
            return Err(CoreError::Message(
                "the TinyASR model is missing. Download it before dictating.".into(),
            ));
        }
        let settings = self.settings()?;
        let mut engine = TinyAsrEngine::new();
        engine.load(&asr, &vad, para.exists().then_some(para.as_path()))?;
        engine.set_threads(settings.inference_threads as usize);
        if lid.is_file() {
            engine.load_lid(&lid, &vad)?;
        }
        *self.engine.lock().unwrap() = Arc::new(engine);
        Ok(())
    }

    pub fn remove_model(&self, file_name: &str) -> Result<(), CoreError> {
        if file_name.contains('/') || file_name.contains('\\') || file_name.contains("..") {
            return Err(CoreError::Message("invalid model file name".into()));
        }
        let path = self.models_dir.join(file_name);
        if path.is_file() {
            std::fs::remove_file(&path).map_err(|e| CoreError::Message(e.to_string()))?;
        }
        let sidecar = path.with_extension("json");
        let _ = std::fs::remove_file(sidecar);
        Ok(())
    }

    pub fn start_recording_flag(&self) -> Result<(), CoreError> {
        if self.recording.swap(true, Ordering::SeqCst) {
            return Err(CoreError::Message("dictation is already running".into()));
        }
        self.cancel.store(false, Ordering::SeqCst);
        Ok(())
    }

    pub fn stop_dictation(&self) {
        self.recording.store(false, Ordering::SeqCst);
    }

    pub fn cancel_dictation(&self) {
        self.cancel.store(true, Ordering::SeqCst);
        self.recording.store(false, Ordering::SeqCst);
    }

    pub fn is_recording(&self) -> bool {
        self.recording.load(Ordering::SeqCst)
    }

    pub fn run_dictation<F>(&self, mut emit: F) -> Result<DictationResult, CoreError>
    where
        F: FnMut(CoreEvent),
    {
        let settings = self.settings()?;
        if !self.engine.lock().unwrap().is_loaded() {
            self.activate_language(&settings.language)?;
        }
        let mut engine = self.engine.lock().unwrap().clone();
        let mut preview = engine.live_preview(&settings.language)?;
        let capture = Capture::start(settings.microphone.as_deref())?;
        emit(CoreEvent::AudioStarted);
        let started = Instant::now();
        let mut pcm = Vec::new();
        let mut previewed = 0;
        let mut last_level = Instant::now();
        let mut auto_stop = AutoStop::default();
        let mut last_auto = Instant::now();

        while self.recording.load(Ordering::SeqCst) && !self.cancel.load(Ordering::SeqCst) {
            if let Some(chunk) = capture.recv_timeout(std::time::Duration::from_millis(50)) {
                append_bounded(&mut pcm, &chunk)?;
                let level = rms_level(&chunk);
                if last_level.elapsed().as_millis() >= 50 {
                    last_level = Instant::now();
                    emit(CoreEvent::AudioLevel {
                        level,
                        elapsed_ms: started.elapsed().as_millis() as u64,
                    });
                }
                if settings.activation_mode == ActivationMode::Auto
                    && auto_stop.observe(level, last_auto.elapsed().as_millis() as u64)
                {
                    self.recording.store(false, Ordering::SeqCst);
                }
                last_auto = Instant::now();
                // Feed only new samples so longer recordings don't stall the meter.
                if pcm.len() - previewed >= vani_audio::TARGET_RATE as usize / 4 {
                    let text = preview(&pcm[previewed..]);
                    previewed = pcm.len();
                    if !text.is_empty() {
                        emit(CoreEvent::TranscriptPartial { text });
                    }
                }
            }
        }
        drop(capture);
        drop(preview);

        if self.cancel.load(Ordering::SeqCst) {
            self.recording.store(false, Ordering::SeqCst);
            return Err(CoreError::Cancelled);
        }

        emit(CoreEvent::EngineProcessing);
        if pcm.len() < 1600 {
            self.recording.store(false, Ordering::SeqCst);
            return Err(CoreError::Message("no speech was captured".into()));
        }

        let duration_ms = started.elapsed().as_millis() as i64;
        let mut language = Self::choose_language(&engine, &settings, &pcm);
        if !Self::engine_supports(&engine, &language) {
            if self.activate_language(&language).is_ok() {
                engine = self.engine.lock().unwrap().clone();
            } else {
                language = settings.language.clone();
            }
        }
        let raw = engine.transcribe_final(&language, &pcm, &settings.custom_vocabulary)?;
        if raw.trim().is_empty() {
            self.recording.store(false, Ordering::SeqCst);
            return Err(CoreError::Message(
                "recognition produced an empty transcript".into(),
            ));
        }
        let final_text = match settings.cleanup_mode {
            CleanupMode::Raw => raw.clone(),
            CleanupMode::Clean => clean_transcript(&raw, &settings.filler_words),
        };
        emit(CoreEvent::TranscriptFinal {
            text: final_text.clone(),
        });

        // Save before OS insertion, but still attempt delivery if storage failed.
        let history = settings.history_enabled.then(|| {
            self.store
                .lock()
                .unwrap()
                .insert_transcript(&raw, &final_text, &language, duration_ms)
        });
        let insert = insert_text(
            &final_text,
            settings.insertion_mode == InsertionMode::Insert,
            settings.restore_clipboard,
        );
        history.transpose()?;

        self.recording.store(false, Ordering::SeqCst);
        Ok(DictationResult {
            raw_text: raw,
            final_text,
            language,
            duration_ms,
            insert,
        })
    }

    fn choose_language(engine: &TinyAsrEngine, settings: &Settings, pcm: &[f32]) -> String {
        if !settings.auto_detect_language {
            return settings.language.clone();
        }
        let langs = engine.languages();
        let candidates: Vec<&str> = langs.iter().map(String::as_str).collect();
        engine
            .detect_language(pcm, &candidates)
            .map(|(lang, _)| lang)
            .unwrap_or_else(|| settings.language.clone())
    }

    fn engine_supports(engine: &TinyAsrEngine, language: &str) -> bool {
        engine
            .languages()
            .iter()
            .any(|code| code == language || code.split('-').next() == language.split('-').next())
    }

    fn asr_file_for(&self, language: &str) -> Result<String, CoreError> {
        let catalog_path = self.models_dir.join("models.json");
        if catalog_path.is_file() {
            let json = std::fs::read_to_string(&catalog_path)
                .map_err(|e| CoreError::Message(e.to_string()))?;
            let resolved = resolve(&parse_catalog(&json)?, library_version());
            if let Some(model) = resolved.iter().find(|m| {
                m.code == language.to_lowercase()
                    || m.code.split('-').next() == language.split('-').next()
            }) {
                return Ok(unpacked_name(&model.file_name));
            }
        }
        // First launch before a catalog cache exists: English pack name from the published catalog.
        if language.starts_with("en") {
            return Ok("en-ru-uk.tzf".into());
        }
        Err(CoreError::Message(format!(
            "download the TinyASR model for {language} first"
        )))
    }
}

pub fn default_paths() -> Result<(PathBuf, PathBuf), CoreError> {
    Ok((vani_platform::db_path()?, models_dir()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_level_matches_the_webview_contract() {
        let event = CoreEvent::AudioLevel {
            level: 0.5,
            elapsed_ms: 1250,
        };
        assert_eq!(
            serde_json::to_value(event).unwrap(),
            serde_json::json!({"type":"audioLevel","level":0.5,"elapsedMs":1250})
        );
    }
}
