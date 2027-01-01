//! Local settings and transcript history. Raw audio is never stored.

use std::path::Path;

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("settings could not be parsed: {0}")]
    Settings(String),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub onboarding_complete: bool,
    pub shortcut: String,
    pub activation_mode: ActivationMode,
    pub microphone: Option<String>,
    pub language: String,
    #[serde(default = "default_auto_detect")]
    pub auto_detect_language: bool,
    pub cleanup_mode: CleanupMode,
    pub filler_words: Vec<String>,
    pub custom_vocabulary: Vec<String>,
    pub insertion_mode: InsertionMode,
    pub restore_clipboard: bool,
    pub history_enabled: bool,
    pub history_retention_days: Option<u32>,
    pub launch_at_login: bool,
    pub inference_threads: u32,
    pub notch: NotchSettings,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum ActivationMode {
    Toggle,
    PushToTalk,
    Auto,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum CleanupMode {
    Raw,
    Clean,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum InsertionMode {
    Insert,
    Clipboard,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct NotchSettings {
    pub enabled: bool,
    pub position: NotchPosition,
    pub size: NotchSize,
    pub theme: NotchTheme,
    pub animation: NotchAnimation,
    pub opacity: f32,
    pub corner_radius: u32,
    pub auto_hide_ms: u32,
    pub always_on_top: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum NotchPosition {
    TopCenter,
    TopLeft,
    TopRight,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum NotchSize {
    Compact,
    Normal,
    Expanded,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum NotchTheme {
    Dark,
    Light,
    System,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum NotchAnimation {
    Off,
    Subtle,
    Fluid,
}

fn default_auto_detect() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        // Provisional development defaults. PRD section 14 still leaves product defaults open.
        Self {
            onboarding_complete: false,
            shortcut: "CommandOrControl+Shift+Space".into(),
            activation_mode: ActivationMode::Toggle,
            microphone: None,
            language: "en".into(),
            auto_detect_language: true,
            cleanup_mode: CleanupMode::Raw,
            filler_words: vec![
                "um".into(),
                "uh".into(),
                "er".into(),
                "ah".into(),
                "like".into(),
                "you know".into(),
            ],
            custom_vocabulary: Vec::new(),
            insertion_mode: InsertionMode::Insert,
            restore_clipboard: true,
            history_enabled: true,
            history_retention_days: None,
            launch_at_login: false,
            inference_threads: 4,
            notch: NotchSettings {
                enabled: true,
                position: NotchPosition::TopCenter,
                size: NotchSize::Normal,
                theme: NotchTheme::System,
                animation: NotchAnimation::Subtle,
                opacity: 0.92,
                corner_radius: 18,
                auto_hide_ms: 1800,
                always_on_top: true,
            },
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transcript {
    pub id: i64,
    pub created_at: String,
    pub raw_text: String,
    pub final_text: String,
    pub language: String,
    pub duration_ms: i64,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, StorageError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                json TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS transcripts (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                created_at TEXT NOT NULL,
                raw_text TEXT NOT NULL,
                final_text TEXT NOT NULL,
                language TEXT NOT NULL,
                duration_ms INTEGER NOT NULL
            );
            ",
        )?;
        Ok(Self { conn })
    }

    pub fn load_settings(&self) -> Result<Settings, StorageError> {
        let json: Option<String> = self
            .conn
            .query_row("SELECT json FROM settings WHERE id = 1", [], |row| {
                row.get(0)
            })
            .optional()?;
        match json {
            Some(json) => {
                serde_json::from_str(&json).map_err(|e| StorageError::Settings(e.to_string()))
            }
            None => Ok(Settings::default()),
        }
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<(), StorageError> {
        let json =
            serde_json::to_string(settings).map_err(|e| StorageError::Settings(e.to_string()))?;
        self.conn.execute(
            "INSERT INTO settings (id, json) VALUES (1, ?1)
             ON CONFLICT(id) DO UPDATE SET json = excluded.json",
            params![json],
        )?;
        Ok(())
    }

    pub fn insert_transcript(
        &self,
        raw_text: &str,
        final_text: &str,
        language: &str,
        duration_ms: i64,
    ) -> Result<Transcript, StorageError> {
        let created_at = Utc::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO transcripts (created_at, raw_text, final_text, language, duration_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![created_at, raw_text, final_text, language, duration_ms],
        )?;
        Ok(Transcript {
            id: self.conn.last_insert_rowid(),
            created_at,
            raw_text: raw_text.into(),
            final_text: final_text.into(),
            language: language.into(),
            duration_ms,
        })
    }

    pub fn list_transcripts(&self, query: Option<&str>) -> Result<Vec<Transcript>, StorageError> {
        let mut stmt = if query.map(|q| !q.trim().is_empty()).unwrap_or(false) {
            self.conn.prepare(
                "SELECT id, created_at, raw_text, final_text, language, duration_ms
                 FROM transcripts
                 WHERE final_text LIKE ?1 OR raw_text LIKE ?1
                 ORDER BY id DESC",
            )?
        } else {
            self.conn.prepare(
                "SELECT id, created_at, raw_text, final_text, language, duration_ms
                 FROM transcripts
                 ORDER BY id DESC",
            )?
        };
        let map = |row: &rusqlite::Row| {
            Ok(Transcript {
                id: row.get(0)?,
                created_at: row.get(1)?,
                raw_text: row.get(2)?,
                final_text: row.get(3)?,
                language: row.get(4)?,
                duration_ms: row.get(5)?,
            })
        };
        let rows = if let Some(q) = query.filter(|q| !q.trim().is_empty()) {
            stmt.query_map(params![format!("%{q}%")], map)?
                .collect::<Result<Vec<_>, _>>()?
        } else {
            stmt.query_map([], map)?.collect::<Result<Vec<_>, _>>()?
        };
        Ok(rows)
    }

    pub fn update_transcript(&self, id: i64, final_text: &str) -> Result<(), StorageError> {
        self.conn.execute(
            "UPDATE transcripts SET final_text = ?1 WHERE id = ?2",
            params![final_text, id],
        )?;
        Ok(())
    }

    pub fn delete_transcript(&self, id: i64) -> Result<(), StorageError> {
        self.conn
            .execute("DELETE FROM transcripts WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn delete_all_transcripts(&self) -> Result<(), StorageError> {
        self.conn.execute("DELETE FROM transcripts", [])?;
        Ok(())
    }

    pub fn apply_retention(&self, days: Option<u32>) -> Result<(), StorageError> {
        let Some(days) = days else { return Ok(()) };
        self.conn.execute(
            "DELETE FROM transcripts WHERE created_at < datetime('now', ?1)",
            params![format!("-{days} days")],
        )?;
        Ok(())
    }
}

pub fn clean_transcript(text: &str, fillers: &[String]) -> String {
    let mut words: Vec<&str> = text.split_whitespace().collect();
    let fillers_lc: Vec<String> = fillers.iter().map(|w| w.to_lowercase()).collect();
    words.retain(|word| {
        let trimmed = word
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        !fillers_lc.iter().any(|f| f == &trimmed)
    });
    let mut deduped: Vec<&str> = Vec::new();
    for word in words {
        if deduped.last().copied() != Some(word) {
            deduped.push(word);
        }
    }
    let mut out = deduped.join(" ");
    if let Some(first) = out.get_mut(0..1) {
        first.make_ascii_uppercase();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_settings_detect_language_automatically() {
        assert!(Settings::default().auto_detect_language);
    }

    #[test]
    fn saved_settings_without_auto_detect_enable_it() {
        let mut value = serde_json::to_value(Settings::default()).unwrap();
        value.as_object_mut().unwrap().remove("autoDetectLanguage");
        let loaded: Settings = serde_json::from_value(value).unwrap();
        assert!(loaded.auto_detect_language);
    }

    #[test]
    fn clean_removes_fillers_and_repeats() {
        let fillers = vec!["um".into(), "uh".into()];
        assert_eq!(
            clean_transcript("um hello hello uh world", &fillers),
            "Hello world"
        );
    }

    #[test]
    fn history_round_trip() {
        let dir = std::env::temp_dir().join(format!("vani-store-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("test.sqlite");
        let store = Store::open(&path).unwrap();
        store.insert_transcript("raw", "final", "en", 1200).unwrap();
        let rows = store.list_transcripts(Some("fin")).unwrap();
        assert_eq!(rows.len(), 1);
        store.delete_all_transcripts().unwrap();
        assert!(store.list_transcripts(None).unwrap().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
