// Pas de console noire sous Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod auth;
mod game;
mod java;
mod loaders;
mod manual;
mod net;
mod optifine;
mod options;
mod skins;
mod store;

use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use store::{Instance, Settings};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

#[cfg(has_pvp_mod)]
const PVP_JAR: &[u8] = include_bytes!("../resources/pvpclient.jar");
#[cfg(not(has_pvp_mod))]
const PVP_JAR: &[u8] = &[];
#[cfg(has_pvp_mod_1710)]
const PVP_JAR_1710: &[u8] = include_bytes!("../resources/pvpclient-1.7.10.jar");
#[cfg(not(has_pvp_mod_1710))]
const PVP_JAR_1710: &[u8] = &[];

/// Forge utilise pour le PvP Client 1.7.10.
const PVP_FORGE_1710: &str = "1.7.10-10.13.4.1614-1.7.10";

fn pvp_jar(mc: &str) -> &'static [u8] {
    match mc {
        "1.8.9" => PVP_JAR,
        "1.7.10" => PVP_JAR_1710,
        _ => &[],
    }
}

fn pvp_versions() -> Vec<&'static str> {
    ["1.8.9", "1.7.10"].into_iter().filter(|v| !pvp_jar(v).is_empty()).collect()
}

fn pvp_instance_1710() -> Instance {
    Instance {
        id: "pvp-client-1710".into(),
        name: "PvP Client 1.7.10".into(),
        loader: "pvp".into(),
        mc_version: "1.7.10".into(),
        loader_version: PVP_FORGE_1710.into(),
        version_type: "release".into(),
        icon: "sword".into(),
        created: store::now(),
        ..Default::default()
    }
}

static LAUNCHING: AtomicBool = AtomicBool::new(false);

type CmdResult<T> = Result<T, String>;

fn err(e: anyhow::Error) -> String {
    // message lisible + cause
    let mut s = e.to_string();
    if let Some(c) = e.chain().nth(1) {
        let c = c.to_string();
        if !s.contains(&c) {
            s = format!("{s} ({c})");
        }
    }
    s
}

fn account_views() -> Value {
    let a = store::load_accounts();
    json!({
        "active": a.active,
        "list": a.list.iter().map(|x| json!({"uuid": x.uuid, "name": x.name})).collect::<Vec<_>>(),
    })
}

fn default_instances() -> Vec<Instance> {
    let now = store::now();
    let mut list = vec![Instance {
        id: "latest-release".into(),
        name: "Derniere version".into(),
        loader: "vanilla".into(),
        version_type: "release".into(),
        icon: "grass".into(),
        latest: true,
        created: now,
        ..Default::default()
    }];
    if !PVP_JAR_1710.is_empty() {
        list.insert(0, pvp_instance_1710());
    }
    if !PVP_JAR.is_empty() {
        list.insert(
            0,
            Instance {
                id: "pvp-client".into(),
                name: "PvP Client 1.8.9".into(),
                loader: "pvp".into(),
                mc_version: "1.8.9".into(),
                loader_version: loaders::PVP_FORGE.into(),
                version_type: "release".into(),
                icon: "sword".into(),
                created: now,
                ..Default::default()
            },
        );
    }
    list
}

fn instances() -> Vec<Instance> {
    if !store::instances_path().exists() {
        let list = default_instances();
        let _ = store::save_instances(&list);
        let _ = std::fs::write(store::root().join(".seeded-pvp1710"), "1");
        return list;
    }
    let mut list = store::load_instances();
    // ajoute une fois l'installation PvP Client 1.7.10 pour ceux qui avaient deja le launcher
    let seeded = store::root().join(".seeded-pvp1710");
    if !PVP_JAR_1710.is_empty() && !seeded.exists() {
        if !list.iter().any(|i| i.loader == "pvp" && i.mc_version == "1.7.10") {
            list.insert(0, pvp_instance_1710());
            let _ = store::save_instances(&list);
        }
        let _ = std::fs::write(seeded, "1");
    }
    list
}

#[tauri::command]
fn get_state() -> Value {
    json!({
        "settings": store::load_settings(),
        "instances": instances(),
        "accounts": account_views(),
        "hasPvpMod": !pvp_versions().is_empty(),
        "pvpVersions": pvp_versions(),
        "pvpForge": {"1.8.9": loaders::PVP_FORGE, "1.7.10": PVP_FORGE_1710},
        "version": env!("CARGO_PKG_VERSION"),
        "root": store::root(),
    })
}

#[tauri::command]
fn save_settings(settings: Settings) -> CmdResult<()> {
    store::write_json(&store::settings_path(), &settings).map_err(err)
}

#[tauri::command]
async fn list_versions(kind: String) -> CmdResult<Value> {
    match kind.as_str() {
        "vanilla" => {
            let (list, latest) = loaders::vanilla_versions().await.map_err(err)?;
            Ok(json!({"versions": list, "latest": latest}))
        }
        "fabric" => Ok(json!(loaders::fabric_info().await.map_err(err)?)),
        "forge" => Ok(json!(loaders::forge_info().await.map_err(err)?)),
        "iris" => loaders::iris_info().await.map_err(err),
        "optifine" => Ok(json!(optifine::versions().await.map_err(err)?)),
        _ => Err("type inconnu".into()),
    }
}

#[tauri::command]
fn save_instance(mut instance: Instance) -> CmdResult<Instance> {
    let mut list = instances();
    if instance.id.is_empty() {
        let base: String = instance
            .name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .trim_matches('-')
            .chars()
            .take(24)
            .collect();
        let base = if base.is_empty() { "installation".to_string() } else { base };
        let mut id = base.clone();
        let mut n = 2;
        while list.iter().any(|i| i.id == id) || store::instance_dir(&id).exists() {
            id = format!("{base}-{n}");
            n += 1;
        }
        instance.id = id;
        instance.created = store::now();
        list.push(instance.clone());
    } else if let Some(old) = list.iter_mut().find(|i| i.id == instance.id) {
        if old.loader != instance.loader || old.mc_version != instance.mc_version || old.loader_version != instance.loader_version {
            instance.installed_id.clear();
        } else {
            instance.installed_id = old.installed_id.clone();
        }
        instance.created = old.created;
        instance.last_played = old.last_played;
        *old = instance.clone();
    } else {
        return Err("installation introuvable".into());
    }
    store::save_instances(&list).map_err(err)?;
    Ok(instance)
}

#[tauri::command]
fn delete_instance(id: String, delete_files: bool) -> CmdResult<()> {
    let mut list = instances();
    list.retain(|i| i.id != id);
    store::save_instances(&list).map_err(err)?;
    if delete_files && !id.is_empty() && !id.contains("..") {
        let _ = std::fs::remove_dir_all(store::instance_dir(&id));
    }
    Ok(())
}

#[tauri::command]
fn open_folder(kind: String, id: Option<String>) -> CmdResult<()> {
    let path = match (kind.as_str(), id) {
        ("root", _) => store::root(),
        ("instance", Some(id)) => store::instance_dir(&id),
        (sub @ ("mods" | "resourcepacks" | "shaderpacks" | "screenshots" | "logs" | "saves"), Some(id)) => store::instance_dir(&id).join(sub),
        _ => return Err("dossier inconnu".into()),
    };
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    open::that_detached(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_url(url: String) -> CmdResult<()> {
    if !url.starts_with("https://") {
        return Err("lien refuse".into());
    }
    open::that_detached(url).map_err(|e| e.to_string())
}

#[tauri::command]
async fn search_mods(query: String, loader: String, mc: String) -> CmdResult<Value> {
    loaders::search_mods(&query, &loader, &mc).await.map_err(err)
}

#[tauri::command]
fn manual_found(id: String) -> bool {
    manual::find(&id).is_some()
}

#[tauri::command]
fn manual_open_page(id: String) -> CmdResult<()> {
    let url = manual::page(&id).ok_or("page inconnue")?;
    open::that_detached(url).map_err(|e| e.to_string())
}

#[tauri::command]
fn manual_import(id: String, name: String, data: String) -> CmdResult<()> {
    use base64::Engine;
    let raw = data.split_once(',').map(|(_, b)| b).unwrap_or(&data);
    let bytes = base64::engine::general_purpose::STANDARD.decode(raw).map_err(|e| e.to_string())?;
    manual::import(&id, &name, &bytes).map_err(err)
}

/// Reapplique tes reglages du jeu (touches...) a toutes les installations deja lancees.
#[tauri::command]
async fn apply_options_all() -> CmdResult<u32> {
    let settings = store::load_settings();
    let mut n = 0;
    for inst in instances() {
        if inst.installed_id.is_empty() {
            continue;
        }
        if let Ok(r) = game::resolve(&inst.installed_id).await {
            if options::apply(&store::instance_dir(&inst.id), &settings.game, &r.base_release).is_ok() {
                n += 1;
            }
        }
    }
    Ok(n)
}

// ---------- Comptes ----------

#[tauri::command]
async fn login(app: AppHandle) -> CmdResult<Value> {
    if let Some(w) = app.get_webview_window("login") {
        let _ = w.destroy();
    }
    let (tx, rx) = tokio::sync::oneshot::channel::<Result<String, String>>();
    let tx = Arc::new(Mutex::new(Some(tx)));
    let tx_nav = tx.clone();
    let url: tauri::Url = auth::login_url().parse().map_err(|e: url::ParseError| e.to_string())?;
    let win = WebviewWindowBuilder::new(&app, "login", WebviewUrl::External(url))
        .title("Connexion Microsoft")
        .inner_size(500.0, 640.0)
        .center()
        .on_navigation(move |u| {
            if u.as_str().starts_with(auth::REDIRECT) {
                let get = |k: &str| u.query_pairs().find(|(key, _)| key == k).map(|(_, v)| v.to_string());
                let res = match get("code") {
                    Some(c) => Ok(c),
                    None => Err(get("error_description").or(get("error")).unwrap_or_else(|| "connexion annulee".into())),
                };
                if let Some(tx) = tx_nav.lock().unwrap().take() {
                    let _ = tx.send(res);
                }
                return false;
            }
            true
        })
        .build()
        .map_err(|e| e.to_string())?;
    let tx_close = tx.clone();
    win.on_window_event(move |e| {
        if matches!(e, WindowEvent::Destroyed | WindowEvent::CloseRequested { .. }) {
            if let Some(tx) = tx_close.lock().unwrap().take() {
                let _ = tx.send(Err("Connexion annulee".into()));
            }
        }
    });
    let res = rx.await.unwrap_or_else(|_| Err("Connexion annulee".into()));
    let _ = win.destroy();
    let code = res?;
    let acc = auth::login_with_code(&code).await.map_err(err)?;
    let mut accs = store::load_accounts();
    accs.list.retain(|a| a.uuid != acc.uuid);
    accs.active = acc.uuid.clone();
    accs.list.push(acc);
    store::save_accounts(&accs).map_err(err)?;
    Ok(account_views())
}

#[tauri::command]
fn switch_account(uuid: String) -> CmdResult<Value> {
    let mut accs = store::load_accounts();
    if accs.list.iter().any(|a| a.uuid == uuid) {
        accs.active = uuid;
        store::save_accounts(&accs).map_err(err)?;
    }
    Ok(account_views())
}

#[tauri::command]
fn logout(uuid: String) -> CmdResult<Value> {
    let mut accs = store::load_accounts();
    accs.list.retain(|a| a.uuid != uuid);
    if accs.active == uuid {
        accs.active = accs.list.first().map(|a| a.uuid.clone()).unwrap_or_default();
    }
    store::save_accounts(&accs).map_err(err)?;
    Ok(account_views())
}

// ---------- Skins ----------

#[tauri::command]
async fn skin_profile() -> CmdResult<Value> {
    skins::profile().await.map_err(err)
}
#[tauri::command]
async fn skin_upload(png: String, variant: String) -> CmdResult<()> {
    skins::upload(&png, &variant).await.map_err(err)
}
#[tauri::command]
fn skin_library() -> Value {
    json!(skins::list())
}
#[tauri::command]
fn skin_add(name: String, variant: String, png: String) -> CmdResult<()> {
    skins::add(&name, &variant, &png).map_err(err)
}
#[tauri::command]
fn skin_remove(id: String) -> CmdResult<()> {
    skins::remove(&id).map_err(err)
}

// ---------- Lancement ----------

async fn install_instance(inst: &mut Instance, progress: &net::Progress) -> anyhow::Result<String> {
    let installed = !inst.installed_id.is_empty()
        && store::versions_dir().join(&inst.installed_id).join(format!("{}.json", inst.installed_id)).exists();
    if installed && !inst.latest {
        return Ok(inst.installed_id.clone());
    }
    progress("Preparation de la version", 0, 1);
    let id = match inst.loader.as_str() {
        "fabric" | "iris" => {
            if inst.loader_version.is_empty() {
                inst.loader_version = loaders::fabric_info().await?.recommended.get("*").cloned().unwrap_or_default();
            }
            loaders::install_fabric(&inst.mc_version, &inst.loader_version).await?
        }
        "optifine" => optifine::install_version(&inst.loader_version).await?,
        "forge" | "pvp" => {
            if inst.loader_version.is_empty() {
                inst.loader_version = loaders::forge_info().await?.recommended.get(&inst.mc_version).cloned().unwrap_or_default();
            }
            loaders::install_forge(&inst.loader_version, progress).await?
        }
        _ => {
            if inst.latest {
                match game::manifest(600).await {
                    Ok(m) => inst.mc_version = m["latest"]["release"].as_str().unwrap_or(&inst.mc_version).to_string(),
                    Err(e) if inst.mc_version.is_empty() => return Err(e),
                    Err(_) => {}
                }
            }
            game::ensure_version_json(&inst.mc_version).await?;
            inst.mc_version.clone()
        }
    };
    inst.installed_id = id.clone();
    Ok(id)
}

fn install_pvp_mod(game_dir: &std::path::Path, mc: &str) -> anyhow::Result<()> {
    let jar = pvp_jar(mc);
    if jar.is_empty() {
        return Ok(());
    }
    let mods = game_dir.join("mods");
    std::fs::create_dir_all(&mods)?;
    let target = mods.join("pvpclient.jar");
    if std::fs::read(&target).map(|b| b != jar).unwrap_or(true) {
        std::fs::write(&target, jar)?;
    }
    Ok(())
}

fn wanted_mods(inst: &Instance) -> Vec<String> {
    let mut v: Vec<String> = inst.mods.iter().map(|m| if m.id.is_empty() { m.slug.clone() } else { m.id.clone() }).collect();
    if inst.loader == "iris" {
        v.extend(loaders::IRIS_MODS.iter().map(|s| s.to_string()));
    }
    v
}

async fn prepare_mods(inst: &Instance, game_dir: &std::path::Path, progress: &net::Progress) -> anyhow::Result<()> {
    let loader = match inst.loader.as_str() {
        "fabric" | "iris" => "fabric",
        "forge" | "pvp" => "forge",
        _ => return Ok(()),
    };
    let mut missing: Vec<String> = vec![];
    if loader == "forge" && !inst.optifine.is_empty() {
        if optifine::find(&inst.optifine).is_some() {
            optifine::install_as_mod(&inst.optifine, game_dir)?;
        } else {
            missing.push(format!("optifine:{}", inst.optifine));
        }
    }
    let mut wanted = wanted_mods(inst);
    // mods CurseForge (bspkrs) : a telecharger par l'utilisateur
    let cf: Vec<String> = wanted.iter().filter_map(|m| m.strip_prefix("cf:").map(String::from)).collect();
    manual::install_cf(&cf, &inst.mc_version, game_dir, &mut missing)?;
    if !missing.is_empty() {
        return Err(manual::needed_error(&missing));
    }
    // modules du PvP Client choisis un par un
    let modules: Vec<String> = wanted.iter().filter_map(|m| m.strip_prefix("pvp:").map(String::from)).collect();
    if wanted.iter().any(|m| m == "pvpclient") || !modules.is_empty() {
        install_pvp_mod(game_dir, &inst.mc_version)?;
        if !modules.is_empty() {
            apply_pvp_modules(game_dir, &modules)?;
        }
    }
    wanted.retain(|m| m != "pvpclient" && !m.starts_with("pvp:") && !m.starts_with("cf:"));
    loaders::ensure_mods(game_dir, &inst.mc_version, loader, &wanted, progress).await
}

/// Les modules du PvP Client que l'on peut cocher a la creation d'une installation Forge 1.8.9.
pub const PVP_MODULES: &[&str] = &["Toggle Sprint", "Old Animations", "FOV", "CPS", "Reach Display", "Armor Status", "Potion Effects", "Sidebar", "Fullbright", "Low Fire", "Borderless", "Chat"];

/// Active seulement les modules choisis dans config/pvpclient.json (quand le choix change).
fn apply_pvp_modules(game_dir: &std::path::Path, modules: &[String]) -> anyhow::Result<()> {
    let marker = game_dir.join(".ember-pvp.json");
    let mut sorted = modules.to_vec();
    sorted.sort();
    if store::read_json::<Vec<String>>(&marker) == sorted {
        return Ok(());
    }
    let cfg = game_dir.join("config").join("pvpclient.json");
    let mut root: Value = store::read_json::<Option<Value>>(&cfg).unwrap_or_else(|| json!({}));
    if !root.is_object() {
        root = json!({});
    }
    for m in PVP_MODULES {
        let on = modules.iter().any(|x| x == m);
        let entry = root.as_object_mut().unwrap().entry(m.to_string()).or_insert_with(|| json!({}));
        if !entry.is_object() {
            *entry = json!({});
        }
        entry["enabled"] = json!(on);
    }
    store::write_json(&cfg, &root)?;
    store::write_json(&marker, &sorted)
}

fn log_tail(path: &std::path::Path) -> String {
    let s = std::fs::read_to_string(path).unwrap_or_default();
    let lines: Vec<&str> = s.lines().collect();
    lines[lines.len().saturating_sub(25)..].join("\n")
}

async fn do_launch(app: &AppHandle, id: &str) -> anyhow::Result<()> {
    let mut list = instances();
    let idx = list.iter().position(|i| i.id == id).ok_or_else(|| anyhow::anyhow!("installation introuvable"))?;
    let mut inst = list[idx].clone();
    let settings = store::load_settings();
    let app2 = app.clone();
    let progress: net::Progress = Arc::new(move |stage: &str, done: u64, total: u64| {
        let _ = app2.emit("progress", json!({"stage": stage, "done": done, "total": total}));
    });

    progress("Connexion au compte", 0, 1);
    let account = auth::active_account().await?;
    let version_id = install_instance(&mut inst, &progress).await?;
    let game_dir = store::instance_dir(&inst.id);
    if inst.loader == "pvp" {
        install_pvp_mod(&game_dir, &inst.mc_version)?;
    }
    prepare_mods(&inst, &game_dir, &progress).await?;
    let ram = if inst.ram > 0 { inst.ram } else { settings.max_ram };
    // taille reelle de l'ecran en pixels : Java 8 (javaw) est "DPI aware", une taille mise a l'echelle
    // (125 %, 150 %...) donnait une fenetre plus petite que l'ecran
    let screen = app.get_webview_window("main").and_then(|w| w.current_monitor().ok().flatten()).map(|m| {
        let sz = m.size();
        (sz.width, sz.height)
    });
    let prepared = game::prepare(
        game::LaunchOptions { version_id: &version_id, game_dir, account: &account, settings: &settings, ram, extra_jvm: &inst.jvm_args, screen },
        &progress,
    )
    .await?;

    if settings.game.enabled && !inst.options_applied {
        options::apply(&prepared.game_dir, &settings.game, &prepared.release_time)?;
        inst.options_applied = true;
    } else if settings.game.sync_keys && !settings.game.keys.is_empty() {
        options::apply_keys(&prepared.game_dir, &settings.game, &prepared.release_time)?;
    }

    let log_path = store::root().join("logs").join(format!("{}.log", inst.id));
    std::fs::create_dir_all(log_path.parent().unwrap())?;
    let log = std::fs::File::create(&log_path)?;
    let mut cmd = std::process::Command::new(&prepared.java);
    cmd.args(&prepared.args).current_dir(&prepared.game_dir).stdout(log.try_clone()?).stderr(log).stdin(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let started = std::time::Instant::now();
    let mut child = cmd.spawn().map_err(|e| anyhow::anyhow!("Impossible de lancer Java ({}) : {e}", prepared.java.display()))?;

    inst.last_played = store::now();
    list[idx] = inst.clone();
    store::save_instances(&list)?;
    let _ = app.emit("game-state", json!({"state": "running", "id": inst.id}));

    let main = app.get_webview_window("main");
    match settings.on_launch.as_str() {
        "hide" => {
            if let Some(w) = &main {
                let _ = w.hide();
            }
        }
        "close" => {
            // laisse 5 s au jeu pour demarrer, puis ferme le launcher
            let app3 = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_secs(5));
                app3.exit(0);
            });
        }
        _ => {}
    }
    let app4 = app.clone();
    std::thread::spawn(move || {
        let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
        if let Some(w) = app4.get_webview_window("main") {
            let _ = w.show();
            let _ = w.unminimize();
            let _ = w.set_focus();
        }
        let crashed = code != 0 && started.elapsed().as_secs() < 600;
        let _ = app4.emit(
            "game-state",
            json!({"state": "exited", "id": inst.id, "code": code, "crashed": crashed, "log": if crashed { log_tail(&log_path) } else { String::new() }}),
        );
    });
    Ok(())
}

#[tauri::command]
async fn launch(app: AppHandle, id: String) -> CmdResult<()> {
    if LAUNCHING.swap(true, Ordering::SeqCst) {
        return Err("Un lancement est deja en cours".into());
    }
    let r = do_launch(&app, &id).await;
    LAUNCHING.store(false, Ordering::SeqCst);
    r.map_err(err)
}

// ---------- Auto-test (utilise par GitHub Actions) ----------

async fn selftest(dir: &str) -> anyhow::Result<String> {
    std::env::set_var("KALIPSO_HOME", dir);
    let mut report = String::new();
    let progress: net::Progress = Arc::new(|_, _, _| {});
    let mut settings = Settings::default();
    settings.fullscreen = true; // pour verifier le plein ecran sans bordure des vieilles versions
    let account = game::offline_account();
    let fabric = loaders::fabric_info().await?;
    let forge = loaders::forge_info().await?;
    let (_, latest) = loaders::vanilla_versions().await?;
    let iris_mc = loaders::iris_info().await?["game_versions"][0].as_str().unwrap_or_default().to_string();
    let cases = vec![
        ("vanilla", "1.8.9".to_string(), String::new()),
        ("vanilla", latest.clone(), String::new()),
        ("fabric", latest.clone(), fabric.recommended["*"].clone()),
        ("pvp", "1.8.9".to_string(), loaders::PVP_FORGE.to_string()),
        ("pvp", "1.7.10".to_string(), PVP_FORGE_1710.to_string()),
        ("iris", iris_mc.clone(), String::new()),
        ("forge", "1.20.1".to_string(), forge.recommended.get("1.20.1").cloned().unwrap_or_default()),
        ("forge", "1.7.10".to_string(), forge.recommended.get("1.7.10").cloned().unwrap_or_default()),
        ("forge", "1.8.9".to_string(), loaders::PVP_FORGE.to_string()),
    ];
    let mut failed = false;
    match optifine::versions().await {
        Ok(m) => report.push_str(&format!("OptiFine : {} versions de MC, 1.8.9 = {:?}\n", m.len(), m.get("1.8.9"))),
        Err(e) => report.push_str(&format!("OptiFine : liste indisponible ({e})\n")),
    }
    match loaders::search_mods("", "forge", "1.8.9").await {
        Ok(v) => report.push_str(&format!("Mods Forge 1.8.9 : {:?}\n", v.as_array().map(|a| a.iter().take(8).map(|m| m["title"].as_str().unwrap_or("").to_string()).collect::<Vec<_>>()))),
        Err(e) => report.push_str(&format!("Recherche de mods impossible ({e})\n")),
    }
    for (loader, mc, lv) in cases {
        let mut inst = Instance { id: format!("t-{loader}-{mc}"), loader: loader.into(), mc_version: mc.clone(), loader_version: lv, ..Default::default() };
        let mref = |id: &str| store::ModRef { id: id.into(), ..Default::default() };
        if loader == "forge" && mc == "1.7.10" {
            inst.mods = vec![mref("better-sprinting"), mref("pvp:CPS"), mref("pvp:Borderless")];
        }
        if loader == "forge" && mc == "1.8.9" {
            inst.mods = vec![mref("pvp:Toggle Sprint"), mref("pvp:FOV"), mref("pvp:CPS")];
        }
        let r: anyhow::Result<String> = async {
            let vid = install_instance(&mut inst, &progress).await?;
            let p = game::prepare(
                game::LaunchOptions { version_id: &vid, game_dir: store::instance_dir(&inst.id), account: &account, settings: &settings, ram: 2048, extra_jvm: "", screen: Some((1920, 1080)) },
                &progress,
            )
            .await?;
            // verifie que tout le classpath existe
            let cp_idx = p.args.iter().position(|a| a == "-cp" || a == "-classpath");
            if let Some(i) = cp_idx {
                for f in p.args[i + 1].split(if cfg!(windows) { ';' } else { ':' }) {
                    if !std::path::Path::new(f).exists() {
                        anyhow::bail!("manquant : {f}");
                    }
                }
            }
            let out = std::process::Command::new(&p.java).arg("-version").output()?;
            if !matches!(loader, "vanilla") {
                let mut g = Settings::default().game;
                g.keys.insert("key.forward".into(), store::KeyBind { code: "KeyW".into(), key: "z".into() });
                g.keys.insert("of.key.zoom".into(), store::KeyBind { code: "KeyC".into(), key: "c".into() });
                options::apply(&p.game_dir, &g, &p.release_time)?;
                let o = std::fs::read_to_string(p.game_dir.join("options.txt"))?;
                report.push_str(&format!("--- options ({}) : {}\n", p.release_time, o.lines().filter(|l| l.starts_with("key_") || l.starts_with("lang")).collect::<Vec<_>>().join(" ")));
            }
            if loader == "forge" && (mc == "1.7.10" || mc == "1.8.9") {
                prepare_mods(&inst, &p.game_dir, &progress).await?;
                let mods: Vec<String> = std::fs::read_dir(p.game_dir.join("mods"))?.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).collect();
                let cfg = std::fs::read_to_string(p.game_dir.join("config/pvpclient.json")).unwrap_or_default().replace(['\n', ' '], "");
                report.push_str(&format!("--- mods {mc} : {mods:?} | config : {cfg}\n"));
            }
            if loader == "iris" {
                let extra = vec!["lithium".to_string()];
                let mut w = wanted_mods(&inst);
                w.extend(extra);
                loaders::ensure_mods(&p.game_dir, &inst.mc_version, "fabric", &w, &progress).await?;
                let mods: Vec<String> = std::fs::read_dir(p.game_dir.join("mods"))?.filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).collect();
                report.push_str(&format!("--- mods Iris : {mods:?}\n"));
            }
            if loader == "pvp" {
                // demarre vraiment le jeu ~60 s pour voir Forge charger le mod (pas d'ecran sur le serveur de test)
                install_pvp_mod(&p.game_dir, &inst.mc_version)?;
                let log = p.game_dir.join("selftest-game.log");
                let f = std::fs::File::create(&log)?;
                let mut child = std::process::Command::new(&p.java).args(&p.args).current_dir(&p.game_dir).stdout(f.try_clone()?).stderr(f).spawn()?;
                for _ in 0..90 {
                    if child.try_wait()?.is_some() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
                let _ = child.kill();
                let text = std::fs::read_to_string(&log).unwrap_or_default();
                let interesting: Vec<&str> = text.lines().filter(|l| l.contains("pvpclient") || l.contains("Mixin") || l.contains("Forge Mod Loader") || l.contains("Exception") || l.contains("LWJGL")).take(40).collect();
                report.push_str(&format!("--- jeu PvP (extrait) ---\n{}\n", interesting.join("\n")));
            }
            Ok(format!("{vid} | java ok: {} | {} args\n    {}", out.status.success(), p.args.len(), p.args.join(" ").replace("0000000000000000", "")))
        }
        .await;
        match r {
            Ok(s) => report.push_str(&format!("OK   {loader} {mc}: {s}\n")),
            Err(e) => {
                failed = true;
                report.push_str(&format!("FAIL {loader} {mc}: {}\n", err(e)));
            }
        }
    }
    if failed {
        anyhow::bail!("{report}");
    }
    Ok(report)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(i) = args.iter().position(|a| a == "--selftest") {
        let dir = args.get(i + 1).cloned().unwrap_or_else(|| "selftest".into());
        let rt = tokio::runtime::Runtime::new().unwrap();
        let (code, text) = match rt.block_on(selftest(&dir)) {
            Ok(r) => (0, r),
            Err(e) => (1, e.to_string()),
        };
        let _ = std::fs::write(std::path::Path::new(&dir).join("selftest.txt"), &text);
        println!("{text}");
        std::process::exit(code);
    }

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            get_state,
            save_settings,
            list_versions,
            save_instance,
            delete_instance,
            open_folder,
            open_url,
            login,
            switch_account,
            logout,
            skin_profile,
            skin_upload,
            skin_library,
            skin_add,
            skin_remove,
            launch,
            search_mods,
            manual_found,
            manual_open_page,
            manual_import,
            apply_options_all
        ])
        .run(tauri::generate_context!())
        .expect("erreur au demarrage du launcher");
}
