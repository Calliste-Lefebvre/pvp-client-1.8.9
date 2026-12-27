//! Fichiers du launcher : parametres, installations, comptes.
//! Tout est range dans %APPDATA%\.kalipsolauncher (Windows).

use anyhow::Result;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub fn root() -> PathBuf {
    if let Ok(p) = std::env::var("KALIPSO_HOME") {
        return PathBuf::from(p);
    }
    let base = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join(".kalipsolauncher");
    // Anciens noms du launcher : on garde le dossier existant (mondes, comptes, reglages).
    if !dir.exists() {
        for name in [".braiselauncher", ".emberlauncher"] {
            let old = base.join(name);
            if old.exists() {
                return old;
            }
        }
    }
    dir
}

pub fn versions_dir() -> PathBuf {
    root().join("versions")
}
pub fn libraries_dir() -> PathBuf {
    root().join("libraries")
}
pub fn assets_dir() -> PathBuf {
    root().join("assets")
}
pub fn runtime_dir() -> PathBuf {
    root().join("runtime")
}
pub fn instances_dir() -> PathBuf {
    root().join("instances")
}
pub fn skins_dir() -> PathBuf {
    root().join("skins")
}
pub fn cache_dir() -> PathBuf {
    root().join("cache")
}

pub fn read_json<T: DeserializeOwned + Default>(path: &Path) -> T {
    std::fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

// ---------- Parametres ----------

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    /// Chemin vers javaw.exe. Vide = Java telecharge automatiquement (recommande).
    pub java_path: String,
    pub max_ram: u32,
    pub jvm_args: String,
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    /// plein ecran "fenetre sans bordure" pour les vieilles versions (alt-tab sans bug)
    pub borderless: bool,
    /// "keep" (rester ouvert), "hide" (cacher puis revenir), "close"
    pub on_launch: String,
    pub show_snapshots: bool,
    pub game: GameOptions,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            java_path: String::new(),
            max_ram: 4096,
            jvm_args: "-XX:+UseG1GC -XX:+UnlockExperimentalVMOptions -XX:G1NewSizePercent=20 -XX:G1ReservePercent=20 -XX:MaxGCPauseMillis=50 -XX:G1HeapRegionSize=32M".into(),
            width: 1280,
            height: 720,
            fullscreen: false,
            borderless: true,
            on_launch: "hide".into(),
            show_snapshots: false,
            game: GameOptions::default(),
        }
    }
}

pub fn settings_path() -> PathBuf {
    root().join("settings.json")
}
pub fn load_settings() -> Settings {
    read_json(&settings_path())
}

// ---------- Installations ----------

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Instance {
    pub id: String,
    pub name: String,
    /// "vanilla", "fabric", "forge" ou "pvp"
    pub loader: String,
    /// version de Minecraft (ex: 1.8.9)
    pub mc_version: String,
    /// version du loader (Forge/Fabric), vide pour vanilla
    pub loader_version: String,
    /// type de la version Minecraft (release, snapshot, old_beta...)
    pub version_type: String,
    pub icon: String,
    /// RAM propre a cette installation (0 = parametres generaux)
    pub ram: u32,
    pub jvm_args: String,
    pub created: u64,
    pub last_played: u64,
    /// id de la version installee (dans versions/), rempli apres la 1re installation
    pub installed_id: String,
    /// installation "latest-release" : suit toujours la derniere version
    pub latest: bool,
    /// mods Modrinth choisis a la creation
    pub mods: Vec<ModRef>,
    /// fichier OptiFine a ajouter (Forge) ou a installer (type OptiFine)
    pub optifine: String,
    /// options du jeu deja appliquees (premier lancement)
    pub options_applied: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct ModRef {
    pub id: String,
    pub slug: String,
    pub title: String,
}

/// Une touche : `code` = position physique (KeyW...), `key` = caractere (z sur AZERTY).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct KeyBind {
    pub code: String,
    pub key: String,
}

/// Reglages du jeu appliques a chaque nouvelle installation.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct GameOptions {
    pub enabled: bool,
    pub keys: std::collections::BTreeMap<String, KeyBind>,
    pub gui_scale: u32,
    pub toggle_sprint: bool,
    pub toggle_crouch: bool,
    pub auto_jump: bool,
    pub french: bool,
    pub render_distance: u32,
    pub max_fps: u32,
    pub vsync: bool,
    pub fov: u32,
    /// remet mes touches a chaque lancement (toutes les installations restent synchronisees)
    pub sync_keys: bool,
}

impl Default for GameOptions {
    fn default() -> Self {
        GameOptions {
            enabled: true,
            keys: Default::default(),
            gui_scale: 2,
            toggle_sprint: true,
            toggle_crouch: false,
            auto_jump: false,
            french: true,
            render_distance: 12,
            max_fps: 260,
            vsync: false,
            fov: 70,
            sync_keys: true,
        }
    }
}

pub fn instances_path() -> PathBuf {
    root().join("instances.json")
}
pub fn load_instances() -> Vec<Instance> {
    read_json(&instances_path())
}
pub fn save_instances(list: &[Instance]) -> Result<()> {
    write_json(&instances_path(), &list)
}
pub fn instance_dir(id: &str) -> PathBuf {
    instances_dir().join(id)
}

// ---------- Comptes ----------

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Account {
    pub uuid: String,
    pub name: String,
    pub ms_refresh_token: String,
    pub mc_token: String,
    /// expiration du jeton Minecraft (secondes Unix)
    pub mc_expires: u64,
    pub xuid: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Accounts {
    pub active: String,
    pub list: Vec<Account>,
}

pub fn accounts_path() -> PathBuf {
    root().join("accounts.json")
}
pub fn load_accounts() -> Accounts {
    read_json(&accounts_path())
}
pub fn save_accounts(a: &Accounts) -> Result<()> {
    write_json(&accounts_path(), a)
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
