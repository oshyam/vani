//! TinyASR stays behind this crate. The rest of vani talks to [`AsrEngine`].

mod catalog;
mod download;
mod engine;

pub use catalog::{
    allowed_url, file_name_from_url, is_helper, language_choices, normalize_code, parse_catalog,
    resolve, unpacked_name, CatalogEntry, ResolvedModel, HELPERS, HF_PREFIX, MODELS_JSON_URL,
};
pub use download::{download_and_unpack, fetch_text, sha256_file, unpack_gz, write_sidecar};
pub use engine::{join_words, library_version, models_ready, AsrEngine, TinyAsrEngine};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AsrError {
    #[error("model catalog error: {0}")]
    Catalog(String),
    #[error("model download failed: {0}")]
    Download(String),
    #[error("model integrity check failed: {0}")]
    Integrity(String),
    #[error("TinyASR is not loaded")]
    NotLoaded,
    #[error("TinyASR error: {0}")]
    Engine(String),
    #[error("no local model is installed for {0}")]
    MissingModel(String),
}
