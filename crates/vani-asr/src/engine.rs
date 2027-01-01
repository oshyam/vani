use std::path::{Path, PathBuf};

use tinyasr::{lid, Event, Models, Options, Session, Transcription, Word};

use crate::AsrError;

pub trait AsrEngine {
    fn load(&mut self, asr: &Path, vad: &Path, para: Option<&Path>) -> Result<(), AsrError>;
    fn unload(&mut self);
    fn is_loaded(&self) -> bool;
    fn languages(&self) -> Vec<String>;
}

pub struct TinyAsrEngine {
    models: Option<Models>,
    lid: Option<lid::Model>,
    asr_path: Option<PathBuf>,
}

impl TinyAsrEngine {
    pub fn new() -> Self {
        Self {
            models: None,
            lid: None,
            asr_path: None,
        }
    }

    pub fn set_threads(&mut self, threads: usize) {
        if let Some(models) = self.models.as_mut() {
            models.set_threads(threads.max(1));
        }
        if let Some(lid) = self.lid.as_mut() {
            lid.set_threads(threads.max(1));
        }
    }

    pub fn load_lid(&mut self, path: &Path, vad: &Path) -> Result<(), AsrError> {
        let mut model = lid::Model::from_file(path).map_err(|e| AsrError::Engine(e.to_string()))?;
        let vad_bytes = std::fs::read(vad).map_err(|e| AsrError::Engine(e.to_string()))?;
        model
            .set_vad(&vad_bytes)
            .map_err(|e| AsrError::Engine(e.to_string()))?;
        self.lid = Some(model);
        Ok(())
    }

    pub fn detect_language(&self, pcm: &[f32], candidates: &[&str]) -> Option<(String, f32)> {
        self.lid.as_ref()?.detect(pcm, candidates)
    }

    pub fn live_preview(&self, lang: &str) -> Result<impl FnMut(&[f32]) -> String + '_, AsrError> {
        let models = self.models.as_ref().ok_or(AsrError::NotLoaded)?;
        let mut session =
            Session::new(models, lang, Options::default()).map_err(AsrError::Engine)?;
        let mut committed = Vec::new();
        let mut partial = String::new();
        Ok(move |chunk: &[f32]| {
            apply_events(&mut committed, &mut partial, session.push(chunk));
            join_preview(&committed, &partial)
        })
    }

    pub fn transcribe_final(
        &self,
        lang: &str,
        pcm: &[f32],
        vocab: &[String],
    ) -> Result<String, AsrError> {
        let models = self.models.as_ref().ok_or(AsrError::NotLoaded)?;
        let mut transcription =
            Transcription::new(models, lang, tinyasr::DEFAULT_BEAM).map_err(AsrError::Engine)?;
        if !vocab.is_empty() {
            let phrases: Vec<&str> = vocab.iter().map(String::as_str).collect();
            transcription.set_context_phrases(&phrases, 0.0);
        }
        transcription.push(pcm);
        transcription.finish();
        let mut words = Vec::new();
        for piece in transcription {
            words.extend(piece);
        }
        Ok(join_words(&words))
    }
}

impl Default for TinyAsrEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AsrEngine for TinyAsrEngine {
    fn load(&mut self, asr: &Path, vad: &Path, para: Option<&Path>) -> Result<(), AsrError> {
        let mut models =
            Models::load_file(asr, vad).map_err(|e| AsrError::Engine(e.to_string()))?;
        if let Some(para) = para {
            if para.exists() {
                models
                    .set_para_file(Some(para))
                    .map_err(|e| AsrError::Engine(e.to_string()))?;
            }
        }
        self.models = Some(models);
        self.asr_path = Some(asr.to_path_buf());
        Ok(())
    }

    fn unload(&mut self) {
        self.models = None;
        self.asr_path = None;
    }

    fn is_loaded(&self) -> bool {
        self.models.is_some()
    }

    fn languages(&self) -> Vec<String> {
        self.models
            .as_ref()
            .map(|m| m.langs().into_iter().map(str::to_string).collect())
            .unwrap_or_default()
    }
}

pub fn join_words(words: &[Word]) -> String {
    let mut out = String::new();
    for word in words {
        if word.text == "\n" || word.text == "\n\n" {
            out.push_str(&word.text);
            continue;
        }
        if !out.is_empty() && !word.join && !out.ends_with('\n') {
            out.push(' ');
        }
        out.push_str(&word.text);
    }
    out.trim().to_string()
}

fn apply_events(committed: &mut Vec<Word>, partial: &mut String, events: Vec<Event>) {
    for event in events {
        match event {
            Event::Commit(words) => {
                committed.extend(words);
                partial.clear();
            }
            Event::Replace(words) => {
                *committed = words;
                partial.clear();
            }
            Event::Partial { open, tail } => {
                let mut preview = open;
                preview.extend(tail);
                *partial = join_words(&preview);
            }
            Event::Eou { .. } => {}
        }
    }
}

fn join_preview(committed: &[Word], partial: &str) -> String {
    let head = join_words(committed);
    match (head.is_empty(), partial.is_empty()) {
        (true, true) => String::new(),
        (true, false) => partial.to_string(),
        (false, true) => head,
        (false, false) => format!("{head} {partial}"),
    }
}

pub fn models_ready(dir: &Path, asr_file: &str) -> bool {
    dir.join(asr_file).is_file() && dir.join("silero_vad.onnx").is_file()
}

pub fn library_version() -> u32 {
    tinyasr::version()
}
