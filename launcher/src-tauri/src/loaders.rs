//! Listes de versions (vanilla, Fabric, Forge) et installation des loaders.

use crate::game;
use crate::java;
use crate::net::{self, Job, Progress};
use crate::store;
use anyhow::{anyhow, bail, Context, Result};
use serde::Serialize;
use serde_json::Value;
use std::io::Read;

const FABRIC_META: &str = "https://meta.fabricmc.net/v2";
const FORGE_MAVEN: &str = "https://maven.minecraftforge.net/net/minecraftforge/forge";
const FORGE_PROMOS: &str = "https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json";

/// Forge 1.8.9 utilise par le PvP Client.
pub const PVP_FORGE: &str = "1.8.9-11.15.1.2318-1.8.9";

#[derive(Serialize)]
pub struct VersionItem {
    pub id: String,
    /// release, snapshot, old_beta, old_alpha
    #[serde(rename = "type")]
    pub kind: String,
    pub date: String,
}

pub async fn vanilla_versions() -> Result<(Vec<VersionItem>, String)> {
    let m = game::manifest(600).await?;
    let latest = m["latest"]["release"].as_str().unwrap_or_default().to_string();
    let list = m["versions"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|v| VersionItem {
            id: v["id"].as_str().unwrap_or_default().into(),
            kind: v["type"].as_str().unwrap_or_default().into(),
            date: v["releaseTime"].as_str().unwrap_or_default().chars().take(10).collect(),
        })
        .collect();
    Ok((list, latest))
}

#[derive(Serialize)]
pub struct LoaderInfo {
    /// versions de Minecraft compatibles (dans l'ordre du manifeste Mojang)
    pub game_versions: Vec<String>,
    /// pour Forge : versions par version de MC ; pour Fabric : liste unique sous la cle "*"
    pub loader_versions: std::collections::BTreeMap<String, Vec<String>>,
    /// version conseillee par version de MC (ou "*")
    pub recommended: std::collections::BTreeMap<String, String>,
}

pub async fn fabric_info() -> Result<LoaderInfo> {
    let cache = store::cache_dir();
    let games = net::cached_json(&format!("{FABRIC_META}/versions/game"), &cache.join("fabric-game.json"), 3600).await?;
    let loaders = net::cached_json(&format!("{FABRIC_META}/versions/loader"), &cache.join("fabric-loader.json"), 3600).await?;
    let game_versions = games.as_array().cloned().unwrap_or_default().iter().filter_map(|g| g["version"].as_str().map(String::from)).collect();
    let lv: Vec<String> = loaders.as_array().cloned().unwrap_or_default().iter().filter_map(|l| l["version"].as_str().map(String::from)).collect();
    let stable = loaders
        .as_array()
        .and_then(|a| a.iter().find(|l| l["stable"].as_bool().unwrap_or(false)))
        .and_then(|l| l["version"].as_str())
        .map(String::from)
        .or_else(|| lv.first().cloned())
        .unwrap_or_default();
    let mut loader_versions = std::collections::BTreeMap::new();
    loader_versions.insert("*".to_string(), lv);
    let mut recommended = std::collections::BTreeMap::new();
    recommended.insert("*".to_string(), stable);
    Ok(LoaderInfo { game_versions, loader_versions, recommended })
}

fn mc_at_least(mc: &str, min: &[u32]) -> bool {
    let parts: Vec<u32> = mc.split('.').map(|p| p.parse().unwrap_or(0)).collect();
    for (i, m) in min.iter().enumerate() {
        let p = parts.get(i).copied().unwrap_or(0);
        if p != *m {
            return p > *m;
        }
    }
    true
}

/// "1.7.10-10.13.4.1614-1.7.10" -> [10, 13, 4, 1614]
fn forge_num(full: &str) -> Vec<u64> {
    full.split('-').nth(1).unwrap_or("").split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

pub async fn forge_info() -> Result<LoaderInfo> {
    let cache = store::cache_dir();
    let path = cache.join("forge-maven-metadata.xml");
    let fresh = std::fs::metadata(&path).and_then(|m| m.modified()).map(|t| t.elapsed().map(|e| e.as_secs() < 3600).unwrap_or(false)).unwrap_or(false);
    let xml = if fresh {
        std::fs::read_to_string(&path)?
    } else {
        match net::get_bytes(&format!("{FORGE_MAVEN}/maven-metadata.xml")).await {
            Ok(b) => {
                let _ = std::fs::create_dir_all(&cache);
                let _ = std::fs::write(&path, &b);
                String::from_utf8_lossy(&b).to_string()
            }
            Err(e) => std::fs::read_to_string(&path).map_err(|_| e)?,
        }
    };
    let promos = net::cached_json(FORGE_PROMOS, &cache.join("forge-promos.json"), 3600).await.unwrap_or(Value::Null);

    let mut loader_versions: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    let mut order: Vec<String> = vec![];
    for part in xml.split("<version>").skip(1) {
        let full = part.split("</version>").next().unwrap_or_default().trim().to_string();
        let mc = full.split('-').next().unwrap_or_default().to_string();
        // on garde les versions de Forge que ce launcher sait installer (1.7.10 et plus)
        if !mc_at_least(&mc, &[1, 7, 10]) || mc.contains("pre") {
            continue;
        }
        if !loader_versions.contains_key(&mc) {
            order.push(mc.clone());
        }
        loader_versions.entry(mc).or_default().push(full);
    }
    for list in loader_versions.values_mut() {
        // la plus recente d'abord (tri par numero, l'ordre du fichier Forge n'est pas fiable)
        list.sort_by(|a, b| forge_num(b).cmp(&forge_num(a)));
    }
    let mut recommended = std::collections::BTreeMap::new();
    for (mc, list) in &loader_versions {
        let promo = promos["promos"][format!("{mc}-recommended")].as_str().or(promos["promos"][format!("{mc}-latest")].as_str());
        let pick = promo
            .and_then(|p| list.iter().find(|full| full.split('-').nth(1) == Some(p)))
            .cloned()
            .or_else(|| list.first().cloned())
            .unwrap_or_default();
        recommended.insert(mc.clone(), pick);
    }
    // ordre : du plus recent au plus ancien, comme le manifeste Mojang
    let (vanilla, _) = vanilla_versions().await.unwrap_or_default();
    let mut game_versions: Vec<String> = vanilla.iter().filter(|v| loader_versions.contains_key(&v.id)).map(|v| v.id.clone()).collect();
    if game_versions.is_empty() {
        order.reverse();
        game_versions = order;
    }
    Ok(LoaderInfo { game_versions, loader_versions, recommended })
}

pub async fn install_fabric(game: &str, loader: &str) -> Result<String> {
    let id = format!("fabric-loader-{loader}-{game}");
    let path = store::versions_dir().join(&id).join(format!("{id}.json"));
    if !path.exists() {
        let v = net::get_json(&format!("{FABRIC_META}/versions/loader/{game}/{loader}/profile/json")).await?;
        let real_id = v["id"].as_str().unwrap_or(&id).to_string();
        let path = store::versions_dir().join(&real_id).join(format!("{real_id}.json"));
        store::write_json(&path, &v)?;
        return Ok(real_id);
    }
    Ok(id)
}

fn read_zip_entry(zip: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Result<Vec<u8>> {
    let mut e = zip.by_name(name).with_context(|| format!("{name} absent de l'installateur Forge"))?;
    let mut buf = Vec::new();
    e.read_to_end(&mut buf)?;
    Ok(buf)
}

pub async fn install_forge(full: &str, progress: &Progress) -> Result<String> {
    let marker = store::versions_dir().join(".forge-installed").join(full);
    if let Ok(id) = std::fs::read_to_string(&marker) {
        if store::versions_dir().join(&id).join(format!("{id}.json")).exists() {
            return Ok(id);
        }
    }
    let installer = store::cache_dir().join("forge").join(format!("forge-{full}-installer.jar"));
    net::download_all(
        vec![Job::new(format!("{FORGE_MAVEN}/{full}/forge-{full}-installer.jar"), installer.clone(), None, None)],
        "Telechargement de Forge",
        progress,
    )
    .await?;
    let mut zip = zip::ZipArchive::new(std::fs::File::open(&installer)?).context("installateur Forge abime")?;
    let profile: Value = serde_json::from_slice(&read_zip_entry(&mut zip, "install_profile.json")?)?;

    let id = if profile.get("versionInfo").is_some() {
        // ancien format (1.7.10 a 1.12.2) : on installe nous-memes
        let info = &profile["versionInfo"];
        let id = info["id"].as_str().ok_or_else(|| anyhow!("id Forge manquant"))?.to_string();
        store::write_json(&store::versions_dir().join(&id).join(format!("{id}.json")), info)?;
        let file = profile["install"]["filePath"].as_str().unwrap_or_default();
        let lib = profile["install"]["path"].as_str().unwrap_or_default();
        if !file.is_empty() && !lib.is_empty() {
            let data = read_zip_entry(&mut zip, file)?;
            let target = store::libraries_dir().join(game::maven_path(lib));
            if let Some(p) = target.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::write(target, data)?;
        }
        id
    } else {
        // format moderne : on lance l'installateur officiel en mode automatique
        let id = profile["version"].as_str().ok_or_else(|| anyhow!("id Forge manquant"))?.to_string();
        let mc = profile["minecraft"].as_str().unwrap_or_else(|| full.split('-').next().unwrap_or_default()).to_string();
        let vanilla = game::ensure_version_json(&mc).await?;
        let comp = vanilla["javaVersion"]["component"].as_str().unwrap_or("jre-legacy").to_string();
        let java = java::ensure_runtime(&comp, progress).await?;
        let root = store::root();
        let lp = root.join("launcher_profiles.json");
        if !lp.exists() {
            std::fs::write(&lp, r#"{"profiles":{},"selectedProfile":"","clientToken":"ember"}"#)?;
        }
        progress("Installation de Forge (1 a 3 min)", 0, 1);
        let log = std::fs::File::create(store::cache_dir().join("forge-install.log"))?;
        let mut cmd = tokio::process::Command::new(&java);
        cmd.arg("-jar").arg(&installer).arg("--installClient").arg(&root).current_dir(&root).stdout(log.try_clone()?).stderr(log);
        #[cfg(windows)]
        cmd.creation_flags(0x0800_0000);
        let status = cmd.status().await.context("impossible de lancer l'installateur Forge")?;
        if !status.success() || !store::versions_dir().join(&id).join(format!("{id}.json")).exists() {
            bail!("L'installation de Forge a echoue (journal : {})", store::cache_dir().join("forge-install.log").display());
        }
        id
    };
    if let Some(p) = marker.parent() {
        std::fs::create_dir_all(p)?;
    }
    std::fs::write(&marker, &id)?;
    Ok(id)
}

// ---------- Iris & Sodium (via Modrinth) ----------

const MODRINTH: &str = "https://api.modrinth.com/v2";
pub const IRIS_MODS: &[&str] = &["sodium", "iris"];

/// Versions de Minecraft ou Iris ET Sodium existent pour Fabric.
pub async fn iris_info() -> Result<Value> {
    let cache = store::cache_dir();
    let mut sets: Vec<Vec<String>> = vec![];
    for slug in IRIS_MODS {
        let p = net::cached_json(&format!("{MODRINTH}/project/{slug}"), &cache.join(format!("modrinth-{slug}.json")), 3600).await?;
        sets.push(p["game_versions"].as_array().cloned().unwrap_or_default().iter().filter_map(|v| v.as_str().map(String::from)).collect());
    }
    let (vanilla, _) = vanilla_versions().await?;
    let list: Vec<String> = vanilla.iter().map(|v| v.id.clone()).filter(|id| sets.iter().all(|s| s.contains(id))).collect();
    Ok(serde_json::json!({ "game_versions": list }))
}

/// Recherche de mods sur Modrinth (les plus telecharges d'abord).
pub async fn search_mods(query: &str, loader: &str, mc: &str) -> Result<Value> {
    let mut u = url::Url::parse(&format!("{MODRINTH}/search")).unwrap();
    let facets = format!(r#"[["categories:{loader}"],["versions:{mc}"],["project_type:mod"]]"#);
    u.query_pairs_mut()
        .append_pair("query", query)
        .append_pair("facets", &facets)
        .append_pair("index", if query.trim().is_empty() { "downloads" } else { "relevance" })
        .append_pair("limit", "40");
    let r = net::get_json(u.as_str()).await?;
    let hits: Vec<Value> = r["hits"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .map(|h| serde_json::json!({
            "id": h["project_id"], "slug": h["slug"], "title": h["title"],
            "description": h["description"], "downloads": h["downloads"], "icon": h["icon_url"],
        }))
        .collect();
    Ok(Value::Array(hits))
}

async fn modrinth_version(project: &str, mc: &str, loader: &str) -> Result<Value> {
    let mut u = url::Url::parse(&format!("{MODRINTH}/project/{project}/version")).unwrap();
    u.query_pairs_mut().append_pair("loaders", &format!(r#"["{loader}"]"#)).append_pair("game_versions", &format!(r#"["{mc}"]"#));
    let list = net::get_json(u.as_str()).await?;
    let arr = list.as_array().cloned().unwrap_or_default();
    // version stable de preference
    arr.iter()
        .find(|v| v["version_type"] == "release")
        .or(arr.first())
        .cloned()
        .ok_or_else(|| anyhow!("{project} n'existe pas encore pour Minecraft {mc}"))
}

/// Installe (ou met a jour, au plus une fois par jour) des mods Modrinth et leurs dependances dans mods/.
pub async fn ensure_mods(game_dir: &std::path::Path, mc: &str, loader: &str, projects: &[String], progress: &Progress) -> Result<()> {
    let mods = game_dir.join("mods");
    std::fs::create_dir_all(&mods)?;
    let state_path = game_dir.join(".ember-mods.json");
    let state: Value = store::read_json::<Option<Value>>(&state_path).unwrap_or(Value::Null);
    let files_ok = state["files"].as_array().map(|f| !f.is_empty() && f.iter().all(|n| mods.join(n.as_str().unwrap_or("?")).exists())).unwrap_or(false);
    let recent = state["checked"].as_u64().map(|t| store::now().saturating_sub(t) < 86400).unwrap_or(false);
    let mut wanted: Vec<String> = projects.to_vec();
    wanted.sort();
    wanted.dedup();
    let same_set = state["projects"] == serde_json::json!(wanted);
    if wanted.is_empty() && state["files"].as_array().map(|f| f.is_empty()).unwrap_or(true) {
        return Ok(());
    }
    if files_ok && recent && state["mc"] == mc && same_set {
        return Ok(());
    }
    progress("Recherche des mods", 0, 1);
    let mut queue: Vec<String> = wanted.clone();
    let mut done_projects = std::collections::HashSet::new();
    let mut jobs = vec![];
    let mut names = vec![];
    while let Some(project) = queue.pop() {
        let v = match modrinth_version(&project, mc, loader).await {
            Ok(v) => v,
            Err(e) if e.to_string().contains("n'existe pas") => {
                // mod pas (encore) disponible pour cette version : on passe
                let _ = e;
                continue;
            }
            Err(e) => {
                if files_ok && same_set {
                    return Ok(()); // hors ligne : on garde ce qui est deja installe
                }
                return Err(e);
            }
        };
        if !done_projects.insert(v["project_id"].as_str().unwrap_or(&project).to_string()) {
            continue;
        }
        let files = v["files"].as_array().cloned().unwrap_or_default();
        let file = files.iter().find(|f| f["primary"].as_bool().unwrap_or(false)).or(files.first()).cloned().ok_or_else(|| anyhow!("fichier introuvable pour {project}"))?;
        let name = file["filename"].as_str().unwrap_or("mod.jar").replace(['/', '\\'], "_");
        jobs.push(Job::new(file["url"].as_str().unwrap_or_default(), mods.join(&name), file["hashes"]["sha1"].as_str().map(String::from), file["size"].as_u64()));
        names.push(name);
        for dep in v["dependencies"].as_array().cloned().unwrap_or_default() {
            if dep["dependency_type"] == "required" {
                if let Some(pid) = dep["project_id"].as_str() {
                    if !done_projects.contains(pid) {
                        queue.push(pid.to_string());
                    }
                }
            }
        }
    }
    net::download_all(jobs, "Telechargement des mods", progress).await?;
    // supprime les anciennes versions installees par le launcher
    for old in state["files"].as_array().cloned().unwrap_or_default() {
        if let Some(n) = old.as_str() {
            if !names.iter().any(|x| x == n) {
                let _ = std::fs::remove_file(mods.join(n));
            }
        }
    }
    store::write_json(&state_path, &serde_json::json!({"mc": mc, "checked": store::now(), "files": names, "projects": wanted}))?;
    Ok(())
}
