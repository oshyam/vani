use serde::{Deserialize, Serialize};

use crate::AsrError;

pub const MODELS_JSON_URL: &str =
    "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models.json";
pub const HF_PREFIX: &str = "https://huggingface.co/TelegramMessenger/TinyASR/";
pub const HELPERS: [&str; 3] = ["tinylid", "tinypar", "silero-vad"];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CatalogEntry {
    pub languages: Vec<String>,
    pub model: String,
    pub version: u32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedModel {
    pub code: String,
    pub url: String,
    pub version: u32,
    pub file_name: String,
}

pub fn parse_catalog(json: &str) -> Result<Vec<CatalogEntry>, AsrError> {
    serde_json::from_str(json).map_err(|e| AsrError::Catalog(e.to_string()))
}

pub fn normalize_code(code: &str) -> String {
    code.trim().replace('_', "-").to_lowercase()
}

pub fn is_helper(code: &str) -> bool {
    HELPERS
        .iter()
        .any(|h| normalize_code(h) == normalize_code(code))
}

pub fn resolve(entries: &[CatalogEntry], lib_version: u32) -> Vec<ResolvedModel> {
    let mut best: Vec<ResolvedModel> = Vec::new();
    for entry in entries {
        if entry.version > lib_version {
            continue;
        }
        if !allowed_url(&entry.model) {
            continue;
        }
        let file_name = file_name_from_url(&entry.model);
        for code in &entry.languages {
            let key = normalize_code(code);
            if let Some(existing) = best.iter_mut().find(|m| m.code == key) {
                if entry.version > existing.version {
                    *existing = ResolvedModel {
                        code: key,
                        url: entry.model.clone(),
                        version: entry.version,
                        file_name: file_name.clone(),
                    };
                }
            } else {
                best.push(ResolvedModel {
                    code: key,
                    url: entry.model.clone(),
                    version: entry.version,
                    file_name: file_name.clone(),
                });
            }
        }
    }
    best
}

pub fn allowed_url(url: &str) -> bool {
    url.starts_with(HF_PREFIX) && !url.contains("..")
}

pub fn file_name_from_url(url: &str) -> String {
    url.rsplit('/').next().unwrap_or("model").to_string()
}

pub fn unpacked_name(gz_name: &str) -> String {
    gz_name.strip_suffix(".gz").unwrap_or(gz_name).to_string()
}

pub fn language_choices(resolved: &[ResolvedModel]) -> Vec<ResolvedModel> {
    resolved
        .iter()
        .filter(|m| !is_helper(&m.code))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Vec<CatalogEntry> {
        parse_catalog(
            r#"[
              {"languages":["silero-vad"],"model":"https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/silero_vad.onnx.gz","version":10},
              {"languages":["en","ru","uk"],"model":"https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/en-ru-uk.tzf.gz","version":10},
              {"languages":["uk"],"model":"https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/uk.tzf.gz","version":11}
            ]"#,
        )
        .unwrap()
    }

    #[test]
    fn resolve_picks_highest_compatible_version() {
        let resolved = resolve(&catalog(), 10);
        let uk = resolved.iter().find(|m| m.code == "uk").unwrap();
        assert!(uk.url.ends_with("en-ru-uk.tzf.gz"));
        let resolved = resolve(&catalog(), 11);
        let uk = resolved.iter().find(|m| m.code == "uk").unwrap();
        assert!(uk.url.ends_with("uk.tzf.gz"));
        let en = resolved.iter().find(|m| m.code == "en").unwrap();
        assert!(en.url.ends_with("en-ru-uk.tzf.gz"));
    }

    #[test]
    fn rejects_foreign_urls() {
        assert!(!allowed_url("https://example.com/model.tzf.gz"));
        assert!(allowed_url(
            "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/en-ru-uk.tzf.gz"
        ));
    }
}
