//! Versions de Minecraft : telechargement (jeu, bibliotheques, ressources) et lancement.

use crate::java;
use crate::net::{self, Job, Progress};
use crate::store::{self, Account, Settings};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{Map, Value};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

pub fn os_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

fn cp_sep() -> &'static str {
    if cfg!(target_os = "windows") { ";" } else { ":" }
}

pub async fn manifest(max_age: u64) -> Result<Value> {
    net::cached_json(MANIFEST_URL, &store::cache_dir().join("version_manifest_v2.json"), max_age).await
}

fn version_json_path(id: &str) -> PathBuf {
    store::versions_dir().join(id).join(format!("{id}.json"))
}

/// Charge le JSON d'une version, en le telechargeant depuis Mojang si besoin.
pub async fn ensure_version_json(id: &str) -> Result<Value> {
    let path = version_json_path(id);
    if let Ok(b) = std::fs::read(&path) {
        if let Ok(v) = serde_json::from_slice::<Value>(&b) {
            return Ok(v);
        }
    }
    let mut m = manifest(600).await?;
    let mut entry = m["versions"].as_array().and_then(|a| a.iter().find(|v| v["id"] == id)).cloned();
    if entry.is_none() {
        m = manifest(0).await?;
        entry = m["versions"].as_array().and_then(|a| a.iter().find(|v| v["id"] == id)).cloned();
    }
    let entry = entry.ok_or_else(|| anyhow!("Version {id} introuvable"))?;
    let url = entry["url"].as_str().unwrap_or_default();
    let job = Job::new(url, path.clone(), entry["sha1"].as_str().map(String::from), None);
    let noop: Progress = std::sync::Arc::new(|_, _, _| {});
    net::download_all(vec![job], "Version", &noop).await?;
    Ok(serde_json::from_slice(&std::fs::read(&path)?)?)
}

/// Fusionne une version "enfant" (Forge, Fabric) avec sa version parente.
fn merge(parent: Value, child: Value) -> Value {
    let mut out = parent.clone();
    let o = out.as_object_mut().unwrap();
    let explicit_jar = child.get("jar").is_some();
    for (k, v) in child.as_object().cloned().unwrap_or_default() {
        match k.as_str() {
            "libraries" => {
                let mut libs = v.as_array().cloned().unwrap_or_default();
                libs.extend(parent["libraries"].as_array().cloned().unwrap_or_default());
                o.insert(k, Value::Array(libs));
            }
            "arguments" => {
                let mut args = Map::new();
                for kind in ["game", "jvm"] {
                    let mut list = parent["arguments"][kind].as_array().cloned().unwrap_or_default();
                    list.extend(v[kind].as_array().cloned().unwrap_or_default());
                    args.insert(kind.into(), Value::Array(list));
                }
                o.insert(k, Value::Object(args));
            }
            "inheritsFrom" => {}
            _ => {
                o.insert(k, v);
            }
        }
    }
    if !explicit_jar {
        o.remove("jar");
    }
    out
}

pub struct Resolved {
    pub json: Value,
    /// date de sortie de la version vanilla
    pub base_release: String,
    /// version vanilla tout en bas de la chaine (ex: 1.8.9)
    pub base_id: String,
}

pub async fn resolve(id: &str) -> Result<Resolved> {
    let mut chain = vec![ensure_version_json(id).await?];
    while let Some(parent) = chain.last().unwrap()["inheritsFrom"].as_str().map(String::from) {
        if chain.len() > 5 {
            bail!("chaine de versions trop longue");
        }
        chain.push(ensure_version_json(&parent).await?);
    }
    let base_id = chain.last().unwrap()["id"].as_str().unwrap_or(id).to_string();
    let base_release = chain.last().unwrap()["releaseTime"].as_str().unwrap_or_default().to_string();
    let mut json = chain.pop().unwrap();
    while let Some(child) = chain.pop() {
        json = merge(json, child);
    }
    Ok(Resolved { json, base_id, base_release })
}

// ---------- Regles (os, fonctionnalites) ----------

fn rules_allow(rules: Option<&Value>, features: &HashMap<&str, bool>) -> bool {
    let Some(rules) = rules.and_then(|r| r.as_array()) else { return true };
    let mut allowed = false;
    for rule in rules {
        let mut matches = true;
        if let Some(os) = rule.get("os") {
            if let Some(name) = os["name"].as_str() {
                if name != os_name() {
                    matches = false;
                }
            }
            if let Some(arch) = os["arch"].as_str() {
                let ours = if cfg!(target_arch = "x86") { "x86" } else if cfg!(target_arch = "aarch64") { "arm64" } else { "x86_64" };
                if arch != ours {
                    matches = false;
                }
            }
        }
        if let Some(f) = rule.get("features").and_then(|f| f.as_object()) {
            for (k, v) in f {
                if features.get(k.as_str()).copied().unwrap_or(false) != v.as_bool().unwrap_or(false) {
                    matches = false;
                }
            }
        }
        if matches {
            allowed = rule["action"] == "allow";
        }
    }
    allowed
}

// ---------- Bibliotheques ----------

/// "groupe:nom:version[:classifier][@ext]" -> chemin maven
pub fn maven_path(name: &str) -> String {
    let (name, ext) = match name.split_once('@') {
        Some((n, e)) => (n, e),
        None => (name, "jar"),
    };
    let p: Vec<&str> = name.split(':').collect();
    if p.len() < 3 {
        return name.to_string();
    }
    let group = p[0].replace('.', "/");
    let file = if p.len() > 3 {
        format!("{}-{}-{}.{}", p[1], p[2], p[3], ext)
    } else {
        format!("{}-{}.{}", p[1], p[2], ext)
    };
    format!("{}/{}/{}/{}", group, p[1], p[2], file)
}

fn lib_key(name: &str) -> String {
    let p: Vec<&str> = name.split('@').next().unwrap_or(name).split(':').collect();
    match p.len() {
        0..=2 => name.to_string(),
        3 => format!("{}:{}", p[0], p[1]),
        _ => format!("{}:{}:{}", p[0], p[1], p[3]),
    }
}

fn fix_url(base: &str) -> String {
    let b = base
        .replace("http://files.minecraftforge.net/maven/", "https://maven.minecraftforge.net/")
        .replace("https://files.minecraftforge.net/maven/", "https://maven.minecraftforge.net/")
        .replace("http://", "https://");
    if b.ends_with('/') { b } else { format!("{b}/") }
}

pub struct Libs {
    pub classpath: Vec<PathBuf>,
    pub natives: Vec<(PathBuf, Vec<String>)>,
    pub jobs: Vec<Job>,
}

fn collect_libraries(v: &Value) -> Libs {
    let features = HashMap::new();
    let libdir = store::libraries_dir();
    let mut seen = HashSet::new();
    let mut out = Libs { classpath: vec![], natives: vec![], jobs: vec![] };
    for lib in v["libraries"].as_array().cloned().unwrap_or_default() {
        if !rules_allow(lib.get("rules"), &features) {
            continue;
        }
        if lib["clientreq"] == Value::Bool(false) {
            continue;
        }
        let name = lib["name"].as_str().unwrap_or_default().to_string();
        if !seen.insert(lib_key(&name)) {
            continue;
        }
        let natives_cls = lib["natives"][os_name()].as_str().map(|c| c.replace("${arch}", "64"));

        // jar principal
        let art = &lib["downloads"]["artifact"];
        if art.is_object() {
            let path = libdir.join(art["path"].as_str().map(String::from).unwrap_or_else(|| maven_path(&name)));
            let url = art["url"].as_str().unwrap_or_default();
            if !url.is_empty() {
                out.jobs.push(Job::new(url, path.clone(), art["sha1"].as_str().map(String::from), art["size"].as_u64()));
            }
            out.classpath.push(path);
        } else if natives_cls.is_none() {
            let rel = maven_path(&name);
            let path = libdir.join(&rel);
            let mut urls = vec![];
            if let Some(base) = lib["url"].as_str() {
                urls.push(format!("{}{}", fix_url(base), rel));
                urls.push(format!("https://maven.minecraftforge.net/{rel}"));
            }
            urls.push(format!("https://libraries.minecraft.net/{rel}"));
            urls.push(format!("https://repo1.maven.org/maven2/{rel}"));
            out.jobs.push(Job { urls, path: path.clone(), sha1: None, size: None, executable: false });
            out.classpath.push(path);
        }

        // natives (anciennes versions : a extraire)
        if let Some(cls) = natives_cls {
            let c = &lib["downloads"]["classifiers"][&cls];
            let (path, job) = if c.is_object() {
                let p = libdir.join(c["path"].as_str().map(String::from).unwrap_or_else(|| maven_path(&format!("{name}:{cls}"))));
                let j = Job::new(c["url"].as_str().unwrap_or_default(), p.clone(), c["sha1"].as_str().map(String::from), c["size"].as_u64());
                (p, j)
            } else {
                let rel = maven_path(&format!("{name}:{cls}"));
                let p = libdir.join(&rel);
                let base = lib["url"].as_str().map(fix_url).unwrap_or_else(|| "https://libraries.minecraft.net/".into());
                (p.clone(), Job::new(format!("{base}{rel}"), p, None, None))
            };
            out.jobs.push(job);
            let exclude = lib["extract"]["exclude"]
                .as_array()
                .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
                .unwrap_or_else(|| vec!["META-INF/".to_string()]);
            out.natives.push((path, exclude));
        }
    }
    out
}

fn extract_natives(natives: &[(PathBuf, Vec<String>)], dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    for (jar, exclude) in natives {
        let file = std::fs::File::open(jar).with_context(|| format!("natives manquantes : {}", jar.display()))?;
        let mut zip = zip::ZipArchive::new(file)?;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i)?;
            let name = entry.name().to_string();
            if entry.is_dir() || exclude.iter().any(|e| name.starts_with(e.as_str())) || name.contains("..") {
                continue;
            }
            let target = dir.join(&name);
            if target.exists() {
                continue;
            }
            if let Some(p) = target.parent() {
                std::fs::create_dir_all(p)?;
            }
            let mut out = std::fs::File::create(&target)?;
            std::io::copy(&mut entry, &mut out)?;
        }
    }
    Ok(())
}

// ---------- Ressources (sons, langues...) ----------

async fn ensure_assets(v: &Value, game_dir: &Path, progress: &Progress) -> Result<(String, PathBuf)> {
    let idx = &v["assetIndex"];
    let id = idx["id"].as_str().or(v["assets"].as_str()).unwrap_or("legacy").to_string();
    let assets = store::assets_dir();
    let index_path = assets.join("indexes").join(format!("{id}.json"));
    if let Some(url) = idx["url"].as_str() {
        net::download_all(
            vec![Job::new(url, index_path.clone(), idx["sha1"].as_str().map(String::from), idx["size"].as_u64())],
            "Index des ressources",
            progress,
        )
        .await?;
    }
    let index: Value = serde_json::from_slice(&std::fs::read(&index_path).context("index des ressources manquant")?)?;
    let objects = index["objects"].as_object().cloned().unwrap_or_default();
    let mut jobs = Vec::with_capacity(objects.len());
    let mut seen = HashSet::new();
    for (_, o) in &objects {
        let hash = o["hash"].as_str().unwrap_or_default();
        if hash.len() < 2 || !seen.insert(hash.to_string()) {
            continue;
        }
        let sub = &hash[..2];
        jobs.push(Job::new(
            format!("https://resources.download.minecraft.net/{sub}/{hash}"),
            assets.join("objects").join(sub).join(hash),
            Some(hash.to_string()),
            o["size"].as_u64(),
        ));
    }
    net::download_all(jobs, "Telechargement des ressources", progress).await?;

    let is_virtual = index["virtual"].as_bool().unwrap_or(false);
    let to_resources = index["map_to_resources"].as_bool().unwrap_or(false);
    let virtual_dir = assets.join("virtual").join(&id);
    if is_virtual || to_resources {
        for (name, o) in &objects {
            let hash = o["hash"].as_str().unwrap_or_default();
            if hash.len() < 2 || name.contains("..") {
                continue;
            }
            let src = assets.join("objects").join(&hash[..2]).join(hash);
            let dests = [
                if is_virtual { Some(virtual_dir.join(name)) } else { None },
                if to_resources { Some(game_dir.join("resources").join(name)) } else { None },
            ];
            for d in dests.into_iter().flatten() {
                if !d.exists() {
                    if let Some(p) = d.parent() {
                        std::fs::create_dir_all(p)?;
                    }
                    std::fs::copy(&src, &d)?;
                }
            }
        }
    }
    let game_assets = if is_virtual { virtual_dir } else if to_resources { game_dir.join("resources") } else { assets.clone() };
    Ok((id, game_assets))
}

// ---------- Preparation complete + ligne de commande ----------

pub struct Prepared {
    pub release_time: String,
    pub java: PathBuf,
    pub args: Vec<String>,
    pub game_dir: PathBuf,
}

fn substitute(s: &str, vars: &HashMap<&str, String>) -> String {
    let mut out = s.to_string();
    for (k, v) in vars {
        if out.contains('$') {
            out = out.replace(&format!("${{{k}}}"), v);
        }
    }
    out
}

fn push_args(list: &Value, features: &HashMap<&str, bool>, vars: &HashMap<&str, String>, out: &mut Vec<String>) {
    for a in list.as_array().cloned().unwrap_or_default() {
        if let Some(s) = a.as_str() {
            out.push(substitute(s, vars));
        } else if rules_allow(a.get("rules"), features) {
            match &a["value"] {
                Value::String(s) => out.push(substitute(s, vars)),
                Value::Array(arr) => {
                    for s in arr.iter().filter_map(|x| x.as_str()) {
                        out.push(substitute(s, vars));
                    }
                }
                _ => {}
            }
        }
    }
}

pub struct LaunchOptions<'a> {
    pub version_id: &'a str,
    pub game_dir: PathBuf,
    pub account: &'a Account,
    pub settings: &'a Settings,
    pub ram: u32,
    pub extra_jvm: &'a str,
    /// taille de l'ecran (pour le plein ecran sans bordure)
    pub screen: Option<(u32, u32)>,
}

pub async fn prepare(opts: LaunchOptions<'_>, progress: &Progress) -> Result<Prepared> {
    progress("Verification des fichiers", 0, 1);
    let Resolved { json: v, base_id, base_release } = resolve(opts.version_id).await?;
    let id = v["id"].as_str().unwrap_or(opts.version_id).to_string();
    let game_dir = opts.game_dir.clone();
    std::fs::create_dir_all(&game_dir)?;

    // Java
    let java = if !opts.settings.java_path.trim().is_empty() {
        PathBuf::from(opts.settings.java_path.trim())
    } else {
        let comp = v["javaVersion"]["component"].as_str().unwrap_or("jre-legacy").to_string();
        java::ensure_runtime(&comp, progress).await?
    };

    // jeu (client.jar)
    let base_jar = store::versions_dir().join(&base_id).join(format!("{base_id}.jar"));
    let client = &v["downloads"]["client"];
    let mut jobs = vec![];
    if let Some(url) = client["url"].as_str() {
        jobs.push(Job::new(url, base_jar.clone(), client["sha1"].as_str().map(String::from), client["size"].as_u64()));
    }
    let libs = collect_libraries(&v);
    jobs.extend(libs.jobs.iter().cloned());

    // config log4j corrigee (faille Log4Shell sur les vieilles versions)
    let mut log_arg = None;
    let logging = &v["logging"]["client"];
    if let (Some(url), Some(fid)) = (logging["file"]["url"].as_str(), logging["file"]["id"].as_str()) {
        let p = store::assets_dir().join("log_configs").join(fid);
        jobs.push(Job::new(url, p.clone(), logging["file"]["sha1"].as_str().map(String::from), logging["file"]["size"].as_u64()));
        if let Some(arg) = logging["argument"].as_str() {
            log_arg = Some(arg.replace("${path}", &p.to_string_lossy()));
        }
    }
    net::download_all(jobs, "Telechargement du jeu", progress).await?;

    // jar de la version finale (comme le launcher officiel : copie du jar vanilla)
    let jar_id = v["jar"].as_str().map(String::from).unwrap_or_else(|| id.clone());
    let jar = store::versions_dir().join(&jar_id).join(format!("{jar_id}.jar"));
    if !jar.exists() {
        if let Some(p) = jar.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::copy(&base_jar, &jar).context("jar du jeu manquant")?;
    }

    let (asset_id, game_assets) = ensure_assets(&v, &game_dir, progress).await?;

    progress("Lancement", 1, 1);
    let natives_dir = store::root().join("natives").join(&id);
    extract_natives(&libs.natives, &natives_dir)?;

    let mut cp: Vec<String> = libs.classpath.iter().map(|p| p.to_string_lossy().to_string()).collect();
    cp.push(jar.to_string_lossy().to_string());
    let classpath = cp.join(cp_sep());

    let acc = opts.account;
    let s = opts.settings;
    let mut vars: HashMap<&str, String> = HashMap::new();
    vars.insert("auth_player_name", acc.name.clone());
    vars.insert("version_name", id.clone());
    vars.insert("game_directory", game_dir.to_string_lossy().to_string());
    vars.insert("assets_root", store::assets_dir().to_string_lossy().to_string());
    vars.insert("game_assets", game_assets.to_string_lossy().to_string());
    vars.insert("assets_index_name", asset_id);
    vars.insert("auth_uuid", acc.uuid.clone());
    vars.insert("auth_access_token", acc.mc_token.clone());
    vars.insert("auth_session", format!("token:{}:{}", acc.mc_token, acc.uuid));
    vars.insert("auth_xuid", acc.xuid.clone());
    vars.insert("clientid", String::new());
    vars.insert("user_type", "msa".into());
    vars.insert("user_properties", "{}".into());
    vars.insert("version_type", v["type"].as_str().unwrap_or("release").into());
    vars.insert("natives_directory", natives_dir.to_string_lossy().to_string());
    vars.insert("launcher_name", "kalipso-launcher".into());
    vars.insert("launcher_version", env!("CARGO_PKG_VERSION").into());
    vars.insert("classpath", classpath.clone());
    vars.insert("classpath_separator", cp_sep().into());
    vars.insert("library_directory", store::libraries_dir().to_string_lossy().to_string());

    // vieilles versions (LWJGL 2) : le vrai plein ecran bugue avec Alt+Tab,
    // on fait une fenetre sans bordure de la taille de l'ecran a la place
    let legacy = v["minecraftArguments"].is_string();
    let borderless = legacy && s.fullscreen && s.borderless && opts.screen.is_some();
    let (win_w, win_h) = if borderless { opts.screen.unwrap() } else { (s.width, s.height) };
    let fullscreen = s.fullscreen && !borderless;
    vars.insert("resolution_width", win_w.to_string());
    vars.insert("resolution_height", win_h.to_string());

    let mut features = HashMap::new();
    features.insert("has_custom_resolution", !fullscreen);
    features.insert("is_demo_user", false);

    let mut args: Vec<String> = vec![];
    let ram = opts.ram.max(512);
    args.push(format!("-Xmx{ram}M"));
    args.push(format!("-Xms{}M", (ram / 2).min(1024).max(256)));
    for a in s.jvm_args.split_whitespace().chain(opts.extra_jvm.split_whitespace()) {
        args.push(a.to_string());
    }
    args.push("-Dlog4j2.formatMsgNoLookups=true".into());
    if borderless {
        args.push("-Dorg.lwjgl.opengl.Window.undecorated=true".into());
    }
    if let Some(a) = log_arg {
        args.push(a);
    }

    if v["arguments"]["jvm"].is_array() {
        push_args(&v["arguments"]["jvm"], &features, &vars, &mut args);
    } else {
        if cfg!(target_os = "windows") {
            args.push("-XX:HeapDumpPath=MojangTricksIntelDriversForPerformance_javaw.exe_minecraft.exe.heapdump".into());
        }
        args.push(format!("-Djava.library.path={}", natives_dir.to_string_lossy()));
        args.push("-cp".into());
        args.push(classpath);
    }
    args.push(v["mainClass"].as_str().ok_or_else(|| anyhow!("mainClass manquant"))?.to_string());

    if let Some(legacy) = v["minecraftArguments"].as_str() {
        for a in legacy.split_whitespace() {
            args.push(substitute(a, &vars));
        }
        if !fullscreen {
            args.extend(["--width".into(), win_w.to_string(), "--height".into(), win_h.to_string()]);
        }
    } else {
        push_args(&v["arguments"]["game"], &features, &vars, &mut args);
    }
    if fullscreen {
        args.push("--fullscreen".into());
    }

    Ok(Prepared { java, args, game_dir, release_time: base_release })
}

/// Pour les tests : un faux compte hors ligne.
#[allow(dead_code)]
pub fn offline_account() -> Account {
    Account { uuid: "00000000000000000000000000000000".into(), name: "Test".into(), mc_token: "0".into(), ..Default::default() }
}

