//! Java telecharge automatiquement depuis les serveurs de Mojang
//! (la bonne version pour chaque version de Minecraft : Java 8, 17, 21...).

use crate::net::{self, Job, Progress};
use crate::store;
use anyhow::{anyhow, Result};
use std::path::PathBuf;

const ALL_URL: &str = "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";

fn platform() -> &'static str {
    if cfg!(target_os = "windows") {
        if cfg!(target_arch = "aarch64") { "windows-arm64" } else if cfg!(target_arch = "x86") { "windows-x86" } else { "windows-x64" }
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") { "mac-os-arm64" } else { "mac-os" }
    } else {
        "linux"
    }
}

fn java_exe(dir: &PathBuf) -> PathBuf {
    if cfg!(target_os = "windows") {
        dir.join("bin").join("javaw.exe")
    } else if cfg!(target_os = "macos") {
        dir.join("jre.bundle/Contents/Home/bin/java")
    } else {
        dir.join("bin").join("java")
    }
}

/// Renvoie le chemin de Java pour ce "component" (ex: jre-legacy = Java 8), en le telechargeant si besoin.
pub async fn ensure_runtime(component: &str, progress: &Progress) -> Result<PathBuf> {
    let dir = store::runtime_dir().join(component);
    let exe = java_exe(&dir);
    let marker = dir.join(".installed");
    if marker.exists() && exe.exists() {
        return Ok(exe);
    }
    progress("Preparation de Java", 0, 1);
    let all = net::cached_json(ALL_URL, &store::cache_dir().join("java-all.json"), 86400).await?;
    let mut entry = all[platform()][component].get(0).cloned();
    if entry.is_none() && platform() == "windows-arm64" {
        // pas de Java ARM pour les vieilles versions : la version x64 marche en emulation
        entry = all["windows-x64"][component].get(0).cloned();
    }
    let entry = entry.ok_or_else(|| anyhow!("Java '{component}' n'existe pas pour ton systeme. Choisis un Java dans les Parametres."))?;
    let manifest_url = entry["manifest"]["url"].as_str().ok_or_else(|| anyhow!("manifeste Java invalide"))?;
    let manifest = net::get_json(manifest_url).await?;
    let files = manifest["files"].as_object().ok_or_else(|| anyhow!("manifeste Java invalide"))?;
    let mut jobs = Vec::new();
    for (path, info) in files {
        let target = dir.join(path);
        match info["type"].as_str() {
            Some("directory") => {
                std::fs::create_dir_all(&target)?;
            }
            Some("file") => {
                let raw = &info["downloads"]["raw"];
                if let Some(url) = raw["url"].as_str() {
                    let mut j = Job::new(url, target, raw["sha1"].as_str().map(String::from), raw["size"].as_u64());
                    j.executable = info["executable"].as_bool().unwrap_or(false);
                    jobs.push(j);
                }
            }
            Some("link") => {
                #[cfg(unix)]
                if let Some(t) = info["target"].as_str() {
                    if let Some(p) = target.parent() {
                        let _ = std::fs::create_dir_all(p);
                    }
                    let _ = std::os::unix::fs::symlink(t, &target);
                }
            }
            _ => {}
        }
    }
    net::download_all(jobs, "Telechargement de Java", progress).await?;
    if !exe.exists() {
        return Err(anyhow!("Java n'a pas pu etre installe ({})", exe.display()));
    }
    std::fs::write(&marker, entry["version"]["name"].as_str().unwrap_or("ok"))?;
    Ok(exe)
}
