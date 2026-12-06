//! Connexion avec un compte Microsoft (obligatoire pour Minecraft Java).
//! Microsoft -> Xbox Live -> XSTS -> Minecraft.

use crate::net::client;
use crate::store::{self, Account};
use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};

pub const CLIENT_ID: &str = "00000000402b5328";
pub const REDIRECT: &str = "https://login.live.com/oauth20_desktop.srf";
const SCOPE: &str = "service::user.auth.xboxlive.com::MBI_SSL";

pub fn login_url() -> String {
    let mut u = url::Url::parse("https://login.live.com/oauth20_authorize.srf").unwrap();
    u.query_pairs_mut()
        .append_pair("client_id", CLIENT_ID)
        .append_pair("response_type", "code")
        .append_pair("scope", SCOPE)
        .append_pair("redirect_uri", REDIRECT)
        .append_pair("prompt", "select_account");
    u.to_string()
}

async fn ms_token(params: &[(&str, &str)]) -> Result<(String, String)> {
    let r = client()
        .post("https://login.live.com/oauth20_token.srf")
        .form(params)
        .send()
        .await
        .context("Impossible de joindre Microsoft")?;
    let v: Value = r.json().await?;
    let access = v["access_token"].as_str().ok_or_else(|| anyhow!("Connexion Microsoft refusee : {}", v["error_description"].as_str().unwrap_or("erreur inconnue")))?;
    let refresh = v["refresh_token"].as_str().unwrap_or_default();
    Ok((access.to_string(), refresh.to_string()))
}

async fn post_json(url: &str, body: Value) -> Result<Value> {
    let r = client()
        .post(url)
        .header("Accept", "application/json")
        .json(&body)
        .send()
        .await
        .with_context(|| format!("Impossible de joindre {url}"))?;
    let status = r.status();
    let text = r.text().await.unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if !status.is_success() {
        if let Some(code) = v["XErr"].as_u64() {
            bail!(match code {
                2148916233 => "Ce compte Microsoft n'a pas de profil Xbox. Connecte-toi une fois sur xbox.com pour le creer, puis reessaie.".to_string(),
                2148916235 => "Xbox Live n'est pas disponible dans ton pays.".to_string(),
                2148916236 | 2148916237 => "Ce compte doit d'abord etre verifie (age) sur xbox.com.".to_string(),
                2148916238 => "Compte enfant : un adulte doit l'ajouter a une famille Microsoft (account.microsoft.com/family).".to_string(),
                _ => format!("Erreur Xbox ({code})"),
            });
        }
        bail!("{url} a repondu {status}");
    }
    Ok(v)
}

/// Termine la connexion a partir d'un jeton Microsoft.
async fn finish(ms_access: &str, ms_refresh: &str) -> Result<Account> {
    let xbl = post_json(
        "https://user.auth.xboxlive.com/user/authenticate",
        json!({
            "Properties": {"AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": ms_access},
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        }),
    )
    .await?;
    let xbl_token = xbl["Token"].as_str().ok_or_else(|| anyhow!("Reponse Xbox invalide"))?;

    let xsts = post_json(
        "https://xsts.auth.xboxlive.com/xsts/authorize",
        json!({
            "Properties": {"SandboxId": "RETAIL", "UserTokens": [xbl_token]},
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        }),
    )
    .await?;
    let xsts_token = xsts["Token"].as_str().ok_or_else(|| anyhow!("Reponse XSTS invalide"))?;
    let uhs = xsts["DisplayClaims"]["xui"][0]["uhs"].as_str().unwrap_or_default();

    let mc = post_json(
        "https://api.minecraftservices.com/authentication/login_with_xbox",
        json!({ "identityToken": format!("XBL3.0 x={uhs};{xsts_token}") }),
    )
    .await?;
    let mc_token = mc["access_token"].as_str().ok_or_else(|| anyhow!("Connexion Minecraft refusee"))?.to_string();
    let expires = mc["expires_in"].as_u64().unwrap_or(86400);

    let r = client()
        .get("https://api.minecraftservices.com/minecraft/profile")
        .bearer_auth(&mc_token)
        .send()
        .await?;
    if r.status().as_u16() == 404 {
        bail!("Ce compte Microsoft ne possede pas Minecraft Java Edition.");
    }
    let profile: Value = r.json().await?;
    let uuid = profile["id"].as_str().ok_or_else(|| anyhow!("Profil Minecraft introuvable"))?.to_string();
    let name = profile["name"].as_str().unwrap_or("Joueur").to_string();

    Ok(Account {
        uuid,
        name,
        ms_refresh_token: ms_refresh.to_string(),
        mc_token,
        mc_expires: store::now() + expires.saturating_sub(300),
        xuid: mc["username"].as_str().unwrap_or_default().to_string(),
    })
}

pub async fn login_with_code(code: &str) -> Result<Account> {
    let (access, refresh) = ms_token(&[
        ("client_id", CLIENT_ID),
        ("code", code),
        ("grant_type", "authorization_code"),
        ("redirect_uri", REDIRECT),
        ("scope", SCOPE),
    ])
    .await?;
    finish(&access, &refresh).await
}

pub async fn refresh(acc: &Account) -> Result<Account> {
    let (access, refresh) = ms_token(&[
        ("client_id", CLIENT_ID),
        ("refresh_token", &acc.ms_refresh_token),
        ("grant_type", "refresh_token"),
        ("redirect_uri", REDIRECT),
        ("scope", SCOPE),
    ])
    .await
    .context("Ta session a expire, reconnecte-toi")?;
    let refresh = if refresh.is_empty() { acc.ms_refresh_token.clone() } else { refresh };
    finish(&access, &refresh).await
}

/// Renvoie le compte actif avec un jeton valide (le renouvelle si besoin).
pub async fn active_account() -> Result<Account> {
    let mut accs = store::load_accounts();
    let acc = accs
        .list
        .iter()
        .find(|a| a.uuid == accs.active)
        .cloned()
        .ok_or_else(|| anyhow!("Connecte-toi d'abord avec ton compte Microsoft"))?;
    if acc.mc_expires > store::now() && !acc.mc_token.is_empty() {
        return Ok(acc);
    }
    let fresh = refresh(&acc).await?;
    for a in accs.list.iter_mut() {
        if a.uuid == fresh.uuid {
            *a = fresh.clone();
        }
    }
    store::save_accounts(&accs)?;
    Ok(fresh)
}
