//! Fichiers du launcher : parametres, installations, comptes.
//! Tout est range dans %APPDATA%\.emberlauncher (Windows).

use anyhow::Result;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub fn root() -> PathBuf {
    if let Ok(p) = std::env::var("EMBER_HOME") {
        return PathBuf::from(p);
    }
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".emberlauncher")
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
    /// "keep" (rester ouvert), "hide" (cacher puis revenir), "close"
    pub on_launch: String,
    pub show_snapshots: bool,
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
            on_launch: "hide".into(),
            show_snapshots: false,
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
