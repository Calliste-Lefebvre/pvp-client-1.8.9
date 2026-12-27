//! Mods qu'on ne peut pas telecharger a la place de l'utilisateur (OptiFine, mods de bspkrs sur CurseForge) :
//! le launcher ouvre la page officielle, l'utilisateur clique sur Download, et le launcher
//! retrouve le fichier dans Telechargements.

use crate::optifine;
use crate::store;
use anyhow::Result;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// (cle, nom affiche, projet CurseForge, morceau du nom de fichier)
pub const BSPKRS: &[(&str, &str, &str, &str)] = &[
    ("armorstatushud", "ArmorStatusHUD (bspkrs)", "armorstatushud", "armorstatushud"),
    ("statuseffecthud", "StatusEffectHUD (bspkrs)", "statuseffecthud", "statuseffecthud"),
    ("bspkrscore", "bspkrsCore (requis par les mods de bspkrs)", "bspkrscore", "bspkrscore"),
    ("fullscreenwindowed", "Fullscreen Windowed (Borderless)", "fullscreen-windowed-borderless-for-minecraft", "fullscreenwindowed"),
];

fn entry(key: &str) -> Option<&'static (&'static str, &'static str, &'static str, &'static str)> {
    BSPKRS.iter().find(|e| e.0 == key)
}

pub fn page(id: &str) -> Option<String> {
    if let Some(file) = id.strip_prefix("optifine:") {
        return Some(optifine::download_page(file));
    }
    let mut p = id.strip_prefix("cf:")?.split(':');
    let (key, mc) = (p.next()?, p.next().unwrap_or(""));
    let e = entry(key)?;
    Some(format!("https://www.curseforge.com/minecraft/mc-mods/{}/files/all?version={mc}", e.2))
}

pub fn title(id: &str) -> String {
    if let Some(file) = id.strip_prefix("optifine:") {
        return format!("OptiFine ({})", file.trim_end_matches(".jar"));
    }
    let key = id.strip_prefix("cf:").and_then(|r| r.split(':').next()).unwrap_or(id);
    let mc = id.rsplit(':').next().unwrap_or("");
    entry(key).map(|e| format!("{} pour {mc}", e.1)).unwrap_or_else(|| id.to_string())
}

fn cache_dir(key: &str, mc: &str) -> PathBuf {
    store::cache_dir().join("manual").join(format!("{key}-{mc}"))
}

fn download_dirs() -> Vec<PathBuf> {
    let mut v = vec![];
    if let Some(d) = dirs::download_dir() {
        v.push(d);
    }
    if let Some(h) = dirs::home_dir() {
        v.push(h.join("Downloads"));
        v.push(h.join("Desktop"));
    }
    v
}

/// Retrouve le fichier (deja connu, ou dans Telechargements) et renvoie son chemin.
pub fn find(id: &str) -> Option<PathBuf> {
    if let Some(file) = id.strip_prefix("optifine:") {
        return optifine::find(file);
    }
    let mut p = id.strip_prefix("cf:")?.split(':');
    let (key, mc) = (p.next()?, p.next().unwrap_or(""));
    let needle = entry(key)?.3;
    let cdir = cache_dir(key, mc);
    if let Some(f) = std::fs::read_dir(&cdir).ok().and_then(|rd| rd.flatten().map(|e| e.path()).find(|p| p.extension().map(|x| x == "jar").unwrap_or(false))) {
        return Some(f);
    }
    // le plus recent qui correspond, de preference avec la bonne version de MC dans le nom
    let mut best: Option<(bool, std::time::SystemTime, PathBuf)> = None;
    for d in download_dirs() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let name = e.file_name().to_string_lossy().to_lowercase();
            if !name.ends_with(".jar") || !name.contains(needle) {
                continue;
            }
            let meta = match e.metadata() {
                Ok(m) if m.len() > 5_000 => m,
                _ => continue,
            };
            let has_mc = name.contains(mc);
            let t = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
            if best.as_ref().map(|b| (has_mc, t) > (b.0, b.1)).unwrap_or(true) {
                best = Some((has_mc, t, e.path()));
            }
        }
    }
    let (_, _, src) = best?;
    std::fs::create_dir_all(&cdir).ok()?;
    let target = cdir.join(src.file_name()?);
    std::fs::copy(&src, &target).ok()?;
    Some(target)
}

/// Fichier choisi a la main.
pub fn import(id: &str, name: &str, data: &[u8]) -> Result<()> {
    let safe = name.replace(['/', '\\'], "_");
    if id.starts_with("optifine:") {
        let tmp = std::env::temp_dir().join(&safe);
        std::fs::write(&tmp, data)?;
        optifine::import(&tmp.to_string_lossy())?;
        return Ok(());
    }
    let mut p = id.strip_prefix("cf:").unwrap_or(id).split(':');
    let (key, mc) = (p.next().unwrap_or(""), p.next().unwrap_or(""));
    let cdir = cache_dir(key, mc);
    let _ = std::fs::remove_dir_all(&cdir);
    std::fs::create_dir_all(&cdir)?;
    std::fs::write(cdir.join(safe), data)?;
    Ok(())
}

pub fn needed_error(ids: &[String]) -> anyhow::Error {
    let list: Vec<Value> = ids.iter().map(|id| json!({"id": id, "title": title(id)})).collect();
    anyhow::anyhow!("MANUAL_NEEDED:{}", Value::Array(list))
}

/// Copie les mods bspkrs choisis dans mods/ (et bspkrsCore). Renvoie ceux qui manquent.
pub fn install_cf(keys: &[String], mc: &str, game_dir: &Path, missing: &mut Vec<String>) -> Result<()> {
    let mut keys: Vec<String> = keys.to_vec();
    if keys.iter().any(|k| k == "armorstatushud" || k == "statuseffecthud") && !keys.iter().any(|k| k == "bspkrscore") {
        keys.push("bspkrscore".into());
    }
    let mods = game_dir.join("mods");
    std::fs::create_dir_all(&mods)?;
    for k in keys {
        let id = format!("cf:{k}:{mc}");
        match find(&id) {
            Some(src) => {
                let target = mods.join(src.file_name().unwrap());
                if !target.exists() {
                    std::fs::copy(&src, &target)?;
                }
            }
            None => missing.push(id),
        }
    }
    Ok(())
}
