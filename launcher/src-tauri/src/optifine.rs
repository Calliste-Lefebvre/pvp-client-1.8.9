//! OptiFine. Sa licence interdit de le redistribuer et de le telecharger a la place de l'utilisateur :
//! le launcher ouvre la page officielle, l'utilisateur clique sur Download, et le launcher
//! detecte le fichier dans le dossier Telechargements puis l'installe tout seul.

use crate::game;
use crate::store;
use anyhow::{anyhow, Context, Result};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;

const DOWNLOADS_PAGE: &str = "https://optifine.net/downloads";

/// Liste des fichiers OptiFine par version de Minecraft (le plus recent d'abord).
pub async fn versions() -> Result<BTreeMap<String, Vec<String>>> {
    let cache = store::cache_dir().join("optifine-downloads.html");
    let fresh = std::fs::metadata(&cache).and_then(|m| m.modified()).map(|t| t.elapsed().map(|e| e.as_secs() < 21600).unwrap_or(false)).unwrap_or(false);
    let html = if fresh {
        std::fs::read_to_string(&cache)?
    } else {
        match crate::net::get_bytes(DOWNLOADS_PAGE).await {
            Ok(b) => {
                let _ = std::fs::create_dir_all(store::cache_dir());
                let _ = std::fs::write(&cache, &b);
                String::from_utf8_lossy(&b).to_string()
            }
            Err(e) => std::fs::read_to_string(&cache).map_err(|_| e)?,
        }
    };
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for part in html.split("?f=").skip(1) {
        let file: String = part.chars().take_while(|c| c.is_ascii_alphanumeric() || "._-".contains(*c)).collect();
        if !file.starts_with("OptiFine_") || !file.ends_with(".jar") {
            continue; // on ignore les "preview"
        }
        if let Some(mc) = mc_of(&file) {
            let list = out.entry(mc).or_default();
            if !list.contains(&file) {
                list.push(file);
            }
        }
    }
    Ok(out)
}

/// OptiFine_1.8.9_HD_U_M5.jar -> 1.8.9
pub fn mc_of(file: &str) -> Option<String> {
    let rest = file.strip_prefix("OptiFine_")?;
    rest.split("_HD").next().map(String::from)
}

/// OptiFine_1.8.9_HD_U_M5.jar -> HD_U_M5
fn edition_of(file: &str) -> String {
    file.trim_end_matches(".jar").split_once("_HD").map(|(_, e)| format!("HD{e}")).unwrap_or_default()
}

pub fn download_page(file: &str) -> String {
    format!("https://optifine.net/adloadx?f={file}")
}

fn cached_path(file: &str) -> PathBuf {
    store::cache_dir().join("optifine").join(file)
}

/// Cherche le fichier : deja connu du launcher, ou fraichement telecharge dans Telechargements.
pub fn find(file: &str) -> Option<PathBuf> {
    let cached = cached_path(file);
    if cached.exists() {
        return Some(cached);
    }
    let mut candidates = vec![];
    if let Some(d) = dirs::download_dir() {
        candidates.push(d.join(file));
    }
    if let Some(h) = dirs::home_dir() {
        candidates.push(h.join("Downloads").join(file));
        candidates.push(h.join("Desktop").join(file));
    }
    for c in candidates {
        // un fichier en cours de telechargement est encore vide ou trop petit
        if std::fs::metadata(&c).map(|m| m.len() > 100_000).unwrap_or(false) {
            if std::fs::create_dir_all(cached.parent().unwrap()).is_ok() && std::fs::copy(&c, &cached).is_ok() {
                return Some(cached);
            }
        }
    }
    None
}

/// Copie un fichier OptiFine choisi a la main.
pub fn import(path: &str) -> Result<String> {
    let p = PathBuf::from(path);
    let name = p.file_name().and_then(|n| n.to_str()).ok_or_else(|| anyhow!("fichier invalide"))?.to_string();
    if !name.starts_with("OptiFine_") {
        anyhow::bail!("Ce fichier ne ressemble pas a OptiFine (OptiFine_....jar)");
    }
    let target = cached_path(&name);
    std::fs::create_dir_all(target.parent().unwrap())?;
    std::fs::copy(&p, &target)?;
    Ok(name)
}

pub struct Missing(pub String);
impl std::fmt::Display for Missing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "OPTIFINE_NEEDED:{}", self.0)
    }
}
impl std::fmt::Debug for Missing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}
impl std::error::Error for Missing {}

pub fn require(file: &str) -> Result<PathBuf> {
    find(file).ok_or_else(|| anyhow::Error::new(Missing(file.to_string())))
}

/// Cree la version "1.8.9-OptiFine_HD_U_M5" (OptiFine seul, sans Forge), comme son installateur.
pub async fn install_version(file: &str) -> Result<String> {
    let mc = mc_of(file).ok_or_else(|| anyhow!("nom de fichier OptiFine inconnu"))?;
    let ed = edition_of(file);
    let id = format!("{mc}-OptiFine_{ed}");
    let json_path = store::versions_dir().join(&id).join(format!("{id}.json"));
    if json_path.exists() {
        return Ok(id);
    }
    let jar = require(file)?;
    let vanilla = game::ensure_version_json(&mc).await?;

    // la bibliotheque OptiFine = le fichier telecharge
    let of_name = format!("optifine:OptiFine:{mc}_{ed}");
    let lib_target = store::libraries_dir().join(game::maven_path(&of_name));
    std::fs::create_dir_all(lib_target.parent().unwrap())?;
    std::fs::copy(&jar, &lib_target)?;

    // launchwrapper : celui d'OptiFine (inclus dans son jar) pour les versions recentes, sinon celui de Mojang
    let mut zip = zip::ZipArchive::new(std::fs::File::open(&jar)?).context("fichier OptiFine abime")?;
    let mut lw_lib = json!({"name": "net.minecraft:launchwrapper:1.12"});
    let lw_ver = zip.by_name("launchwrapper-of.txt").ok().map(|mut e| {
        let mut s = String::new();
        let _ = e.read_to_string(&mut s);
        s.trim().to_string()
    });
    if let Some(v) = lw_ver.filter(|v| !v.is_empty()) {
        let mut data = vec![];
        zip.by_name(&format!("launchwrapper-of-{v}.jar")).context("launchwrapper d'OptiFine introuvable")?.read_to_end(&mut data)?;
        let name = format!("optifine:launchwrapper-of:{v}");
        let t = store::libraries_dir().join(game::maven_path(&name));
        std::fs::create_dir_all(t.parent().unwrap())?;
        std::fs::write(&t, data)?;
        lw_lib = json!({ "name": name });
    }

    let mut v = json!({
        "id": id,
        "inheritsFrom": mc,
        "type": "release",
        "mainClass": "net.minecraft.launchwrapper.Launch",
        "libraries": [ { "name": of_name }, lw_lib ],
    });
    if let Some(args) = vanilla["minecraftArguments"].as_str() {
        v["minecraftArguments"] = json!(format!("{args} --tweakClass optifine.OptiFineTweaker"));
    } else {
        v["arguments"] = json!({ "game": ["--tweakClass", "optifine.OptiFineTweaker"] });
    }
    store::write_json(&json_path, &v)?;
    Ok(id)
}

/// Pour Forge : OptiFine se met simplement dans mods/.
pub fn install_as_mod(file: &str, game_dir: &std::path::Path) -> Result<()> {
    let jar = require(file)?;
    let mods = game_dir.join("mods");
    std::fs::create_dir_all(&mods)?;
    // retire les autres versions d'OptiFine
    if let Ok(rd) = std::fs::read_dir(&mods) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("OptiFine_") && n != file {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    let target = mods.join(file);
    if !target.exists() {
        std::fs::copy(jar, target)?;
    }
    Ok(())
}

#[allow(dead_code)]
pub fn as_value(m: &BTreeMap<String, Vec<String>>) -> Value {
    json!(m)
}
