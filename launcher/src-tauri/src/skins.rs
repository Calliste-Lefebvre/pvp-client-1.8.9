//! Skins : skin actuel du compte, envoi d'un nouveau skin, bibliotheque locale.

use crate::auth;
use crate::net::client;
use crate::store;
use anyhow::{anyhow, bail, Result};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const B64: base64::engine::GeneralPurpose = base64::engine::general_purpose::STANDARD;

pub async fn profile() -> Result<Value> {
    let acc = auth::active_account().await?;
    let p: Value = client()
        .get("https://api.minecraftservices.com/minecraft/profile")
        .bearer_auth(&acc.mc_token)
        .send()
        .await?
        .json()
        .await?;
    let active = p["skins"].as_array().and_then(|a| a.iter().find(|s| s["state"] == "ACTIVE")).cloned().unwrap_or(Value::Null);
    let mut data_url = String::new();
    if let Some(url) = active["url"].as_str() {
        let bytes = client().get(url.replace("http://", "https://")).send().await?.bytes().await?;
        data_url = format!("data:image/png;base64,{}", B64.encode(&bytes));
    }
    Ok(json!({
        "name": p["name"],
        "uuid": p["id"],
        "skin": data_url,
        "variant": active["variant"].as_str().unwrap_or("CLASSIC").to_lowercase(),
    }))
}

fn decode_png(data: &str) -> Result<Vec<u8>> {
    let raw = data.split_once(",").map(|(_, b)| b).unwrap_or(data);
    let bytes = B64.decode(raw.trim())?;
    if bytes.len() < 24 || &bytes[1..4] != b"PNG" {
        bail!("Ce fichier n'est pas une image PNG");
    }
    // largeur/hauteur dans l'en-tete PNG
    let w = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let h = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    if w != 64 || (h != 64 && h != 32) {
        bail!("Un skin doit faire 64x64 (ou 64x32) pixels, celui-ci fait {w}x{h}");
    }
    Ok(bytes)
}

pub async fn upload(png: &str, variant: &str) -> Result<()> {
    let bytes = decode_png(png)?;
    let acc = auth::active_account().await?;
    let part = reqwest::multipart::Part::bytes(bytes).file_name("skin.png").mime_str("image/png")?;
    let form = reqwest::multipart::Form::new()
        .text("variant", if variant == "slim" { "slim" } else { "classic" })
        .part("file", part);
    let r = client()
        .post("https://api.minecraftservices.com/minecraft/profile/skins")
        .bearer_auth(&acc.mc_token)
        .multipart(form)
        .send()
        .await?;
    if !r.status().is_success() {
        let t = r.text().await.unwrap_or_default();
        return Err(anyhow!("Minecraft a refuse le skin : {t}"));
    }
    Ok(())
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct SkinEntry {
    pub id: String,
    pub name: String,
    pub variant: String,
    #[serde(skip_deserializing)]
    pub data: String,
}

fn library_path() -> std::path::PathBuf {
    store::skins_dir().join("library.json")
}

pub fn list() -> Vec<SkinEntry> {
    let mut l: Vec<SkinEntry> = store::read_json(&library_path());
    for s in l.iter_mut() {
        if let Ok(b) = std::fs::read(store::skins_dir().join(format!("{}.png", s.id))) {
            s.data = format!("data:image/png;base64,{}", B64.encode(b));
        }
    }
    l
}

pub fn add(name: &str, variant: &str, png: &str) -> Result<()> {
    let bytes = decode_png(png)?;
    let id = uuid::Uuid::new_v4().simple().to_string();
    std::fs::create_dir_all(store::skins_dir())?;
    std::fs::write(store::skins_dir().join(format!("{id}.png")), bytes)?;
    let mut l: Vec<SkinEntry> = store::read_json(&library_path());
    l.push(SkinEntry { id, name: name.into(), variant: variant.into(), data: String::new() });
    store::write_json(&library_path(), &l)
}

pub fn remove(id: &str) -> Result<()> {
    let mut l: Vec<SkinEntry> = store::read_json(&library_path());
    l.retain(|s| s.id != id);
    let _ = std::fs::remove_file(store::skins_dir().join(format!("{id}.png")));
    store::write_json(&library_path(), &l)
}
