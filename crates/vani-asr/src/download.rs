use std::io::Write;
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use crate::catalog::{allowed_url, unpacked_name};
use crate::AsrError;

pub async fn fetch_text(url: &str) -> Result<String, AsrError> {
    if url != crate::catalog::MODELS_JSON_URL && !allowed_url(url) {
        return Err(AsrError::Download(
            "refusing to download from an unexpected host".into(),
        ));
    }
    let response = reqwest::Client::new()
        .get(url)
        .send()
        .await
        .map_err(|e| AsrError::Download(e.to_string()))?;
    if !response.status().is_success() {
        return Err(AsrError::Download(format!("HTTP {}", response.status())));
    }
    response
        .text()
        .await
        .map_err(|e| AsrError::Download(e.to_string()))
}

pub async fn download_and_unpack(
    url: &str,
    dest_dir: &Path,
    mut on_progress: impl FnMut(u64, Option<u64>),
) -> Result<PathBuf, AsrError> {
    if !allowed_url(url) {
        return Err(AsrError::Download(
            "refusing to download from an unexpected host".into(),
        ));
    }
    tokio::fs::create_dir_all(dest_dir)
        .await
        .map_err(|e| AsrError::Download(e.to_string()))?;

    let gz_name = crate::catalog::file_name_from_url(url);
    let unpacked = dest_dir.join(unpacked_name(&gz_name));
    let part = dest_dir.join(format!("{gz_name}.part"));

    let response = reqwest::Client::new()
        .get(url)
        .send()
        .await
        .map_err(|e| AsrError::Download(e.to_string()))?;
    if !response.status().is_success() {
        return Err(AsrError::Download(format!("HTTP {}", response.status())));
    }
    let total = response.content_length();
    let mut stream = response.bytes_stream();
    let mut file = tokio::fs::File::create(&part)
        .await
        .map_err(|e| AsrError::Download(e.to_string()))?;
    let mut downloaded = 0_u64;
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|e| AsrError::Download(e.to_string()))?;
        file.write_all(&chunk)
            .await
            .map_err(|e| AsrError::Download(e.to_string()))?;
        downloaded += chunk.len() as u64;
        on_progress(downloaded, total);
    }
    file.flush()
        .await
        .map_err(|e| AsrError::Download(e.to_string()))?;
    drop(file);

    unpack_gz(&part, &unpacked)?;
    let _ = tokio::fs::remove_file(&part).await;
    if unpacked.metadata().map(|m| m.len()).unwrap_or(0) == 0 {
        let _ = std::fs::remove_file(&unpacked);
        return Err(AsrError::Integrity("downloaded file was empty".into()));
    }
    Ok(unpacked)
}

pub fn unpack_gz(src: &Path, dest: &Path) -> Result<(), AsrError> {
    let input = std::fs::File::open(src).map_err(|e| AsrError::Download(e.to_string()))?;
    let mut decoder = GzDecoder::new(input);
    let tmp = dest.with_extension("tmp");
    let mut output = std::fs::File::create(&tmp).map_err(|e| AsrError::Download(e.to_string()))?;
    std::io::copy(&mut decoder, &mut output).map_err(|e| AsrError::Integrity(e.to_string()))?;
    output
        .flush()
        .map_err(|e| AsrError::Download(e.to_string()))?;
    std::fs::rename(&tmp, dest).map_err(|e| AsrError::Download(e.to_string()))?;
    Ok(())
}

pub fn sha256_file(path: &Path) -> Result<String, AsrError> {
    let bytes = std::fs::read(path).map_err(|e| AsrError::Integrity(e.to_string()))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(hex::encode(hasher.finalize()))
}

pub fn write_sidecar(path: &Path, url: &str, version: u32, sha256: &str) -> Result<(), AsrError> {
    let sidecar = path.with_extension("json");
    let body = serde_json::json!({
        "url": url,
        "version": version,
        "sha256": sha256,
    });
    let mut file = std::fs::File::create(sidecar).map_err(|e| AsrError::Download(e.to_string()))?;
    file.write_all(body.to_string().as_bytes())
        .map_err(|e| AsrError::Download(e.to_string()))?;
    Ok(())
}
