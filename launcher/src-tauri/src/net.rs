//! Telechargements (en parallele, avec verification de taille / sha1).

use anyhow::{anyhow, bail, Context, Result};
use futures::{stream, StreamExt};
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

pub type Progress = Arc<dyn Fn(&str, u64, u64) + Send + Sync>;

pub fn client() -> &'static reqwest::Client {
    static C: OnceLock<reqwest::Client> = OnceLock::new();
    C.get_or_init(|| {
        reqwest::Client::builder()
            .user_agent(concat!("KalipsoLauncher/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(std::time::Duration::from_secs(15))
            .timeout(std::time::Duration::from_secs(300))
            .pool_max_idle_per_host(64)
            .build()
            .expect("client http")
    })
}

pub async fn get_json(url: &str) -> Result<serde_json::Value> {
    let r = client().get(url).send().await.with_context(|| format!("Connexion impossible : {url}"))?;
    if !r.status().is_success() {
        bail!("{} a repondu {}", url, r.status());
    }
    Ok(r.json().await?)
}

pub async fn get_bytes(url: &str) -> Result<Vec<u8>> {
    let r = client().get(url).send().await.with_context(|| format!("Connexion impossible : {url}"))?;
    if !r.status().is_success() {
        bail!("{} a repondu {}", url, r.status());
    }
    Ok(r.bytes().await?.to_vec())
}

/// Lit un JSON depuis le cache, ou le telecharge (et le met en cache).
pub async fn cached_json(url: &str, path: &Path, max_age_secs: u64) -> Result<serde_json::Value> {
    let fresh = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .map(|t| t.elapsed().map(|e| e.as_secs() < max_age_secs).unwrap_or(false))
        .unwrap_or(false);
    if fresh {
        if let Ok(v) = serde_json::from_slice(&std::fs::read(path)?) {
            return Ok(v);
        }
    }
    match get_json(url).await {
        Ok(v) => {
            if let Some(p) = path.parent() {
                let _ = std::fs::create_dir_all(p);
            }
            let _ = std::fs::write(path, serde_json::to_vec(&v)?);
            Ok(v)
        }
        Err(e) => {
            // hors ligne : on reprend le cache meme ancien
            if let Ok(b) = std::fs::read(path) {
                if let Ok(v) = serde_json::from_slice(&b) {
                    return Ok(v);
                }
            }
            Err(e)
        }
    }
}

#[derive(Clone, Debug)]
pub struct Job {
    /// une ou plusieurs adresses (essayees dans l'ordre)
    pub urls: Vec<String>,
    pub path: PathBuf,
    pub sha1: Option<String>,
    pub size: Option<u64>,
    pub executable: bool,
}

impl Job {
    pub fn new(url: impl Into<String>, path: PathBuf, sha1: Option<String>, size: Option<u64>) -> Self {
        Job { urls: vec![url.into()], path, sha1, size, executable: false }
    }

    /// Vrai si le fichier est deja la (controle rapide : existence + taille).
    pub fn is_done(&self) -> bool {
        match std::fs::metadata(&self.path) {
            Ok(m) if m.is_file() => match self.size {
                Some(s) => m.len() == s,
                None => m.len() > 0,
            },
            _ => false,
        }
    }
}

fn sha1_hex(data: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(data);
    hex::encode(h.finalize())
}

async fn fetch_one(job: &Job) -> Result<()> {
    let mut last_err = anyhow!("aucune adresse");
    for url in &job.urls {
        for attempt in 0..3 {
            match get_bytes(url).await {
                Ok(data) => {
                    if let Some(expected) = &job.sha1 {
                        if !expected.is_empty() && sha1_hex(&data) != expected.to_lowercase() {
                            last_err = anyhow!("fichier corrompu : {url}");
                            continue;
                        }
                    }
                    if let Some(p) = job.path.parent() {
                        tokio::fs::create_dir_all(p).await?;
                    }
                    let mut tmp = job.path.clone().into_os_string();
                    tmp.push(".part");
                    let tmp = PathBuf::from(tmp);
                    tokio::fs::write(&tmp, &data).await?;
                    tokio::fs::rename(&tmp, &job.path).await?;
                    #[cfg(unix)]
                    if job.executable {
                        use std::os::unix::fs::PermissionsExt;
                        let _ = std::fs::set_permissions(&job.path, std::fs::Permissions::from_mode(0o755));
                    }
                    return Ok(());
                }
                Err(e) => {
                    last_err = e;
                    // une 404 ne sert a rien de reessayer sur la meme adresse
                    if last_err.to_string().contains("404") {
                        break;
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(400 * (attempt + 1))).await;
                }
            }
        }
    }
    Err(last_err)
}

/// Telecharge tout ce qui manque. `stage` est le texte affiche dans la barre de progression.
pub async fn download_all(jobs: Vec<Job>, stage: &str, progress: &Progress) -> Result<()> {
    let todo: Vec<Job> = jobs.into_iter().filter(|j| !j.is_done()).collect();
    if todo.is_empty() {
        return Ok(());
    }
    let total = todo.len() as u64;
    let done = Arc::new(AtomicU64::new(0));
    progress(stage, 0, total);
    let results: Vec<Result<()>> = stream::iter(todo.into_iter().map(|job| {
        let done = done.clone();
        let progress = progress.clone();
        let stage = stage.to_string();
        async move {
            let r = fetch_one(&job).await.with_context(|| format!("Echec du telechargement de {}", job.path.display()));
            let n = done.fetch_add(1, Ordering::Relaxed) + 1;
            progress(&stage, n, total);
            r
        }
    }))
    .buffer_unordered(32)
    .collect()
    .await;
    for r in results {
        r?;
    }
    Ok(())
}
