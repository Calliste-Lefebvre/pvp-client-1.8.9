//! Ecrit tes reglages (touches, echelle de l'interface, toggle sprint...) dans options.txt.
//! Avant la 1.13 les touches sont des numeros (LWJGL 2), apres ce sont des noms (key.keyboard.w).

use crate::store::{GameOptions, KeyBind};
use anyhow::Result;
use std::path::Path;

fn lwjgl2(code: &str) -> Option<i32> {
    let letters = [
        ("A", 30), ("B", 48), ("C", 46), ("D", 32), ("E", 18), ("F", 33), ("G", 34), ("H", 35), ("I", 23), ("J", 36), ("K", 37), ("L", 38), ("M", 50),
        ("N", 49), ("O", 24), ("P", 25), ("Q", 16), ("R", 19), ("S", 31), ("T", 20), ("U", 22), ("V", 47), ("W", 17), ("X", 45), ("Y", 21), ("Z", 44),
    ];
    if let Some(l) = code.strip_prefix("Key") {
        return letters.iter().find(|(k, _)| *k == l).map(|(_, v)| *v);
    }
    if let Some(d) = code.strip_prefix("Digit") {
        let n: i32 = d.parse().ok()?;
        return Some(if n == 0 { 11 } else { n + 1 });
    }
    if let Some(f) = code.strip_prefix('F') {
        if let Ok(n) = f.parse::<i32>() {
            return Some(match n {
                1..=10 => 58 + n,
                11 => 87,
                12 => 88,
                _ => return None,
            });
        }
    }
    if let Some(d) = code.strip_prefix("Numpad") {
        let map = [("0", 82), ("1", 79), ("2", 80), ("3", 81), ("4", 75), ("5", 76), ("6", 77), ("7", 71), ("8", 72), ("9", 73)];
        return map.iter().find(|(k, _)| *k == d).map(|(_, v)| *v);
    }
    Some(match code {
        "Space" => 57,
        "ShiftLeft" => 42,
        "ShiftRight" => 54,
        "ControlLeft" => 29,
        "ControlRight" => 157,
        "AltLeft" => 56,
        "AltRight" => 184,
        "Tab" => 15,
        "Escape" => 1,
        "Enter" => 28,
        "Backspace" => 14,
        "Slash" => 53,
        "Minus" => 12,
        "Equal" => 13,
        "Comma" => 51,
        "Period" => 52,
        "Semicolon" => 39,
        "Quote" => 40,
        "BracketLeft" => 26,
        "BracketRight" => 27,
        "Backslash" => 43,
        "Backquote" => 41,
        "CapsLock" => 58,
        "ArrowUp" => 200,
        "ArrowDown" => 208,
        "ArrowLeft" => 203,
        "ArrowRight" => 205,
        "Insert" => 210,
        "Delete" => 211,
        "Home" => 199,
        "End" => 207,
        "PageUp" => 201,
        "PageDown" => 209,
        "Mouse0" => -100,
        "Mouse2" => -99,
        "Mouse1" => -98,
        "Mouse3" => -97,
        "Mouse4" => -96,
        "None" => 0,
        _ => return None,
    })
}

fn glfw(code: &str) -> Option<String> {
    if let Some(l) = code.strip_prefix("Key") {
        return Some(format!("key.keyboard.{}", l.to_lowercase()));
    }
    if let Some(d) = code.strip_prefix("Digit") {
        return Some(format!("key.keyboard.{d}"));
    }
    if let Some(d) = code.strip_prefix("Numpad") {
        if d.len() == 1 {
            return Some(format!("key.keyboard.keypad.{d}"));
        }
    }
    if code.starts_with('F') && code[1..].parse::<u32>().is_ok() {
        return Some(format!("key.keyboard.{}", code.to_lowercase()));
    }
    let s = match code {
        "Space" => "key.keyboard.space",
        "ShiftLeft" => "key.keyboard.left.shift",
        "ShiftRight" => "key.keyboard.right.shift",
        "ControlLeft" => "key.keyboard.left.control",
        "ControlRight" => "key.keyboard.right.control",
        "AltLeft" => "key.keyboard.left.alt",
        "AltRight" => "key.keyboard.right.alt",
        "Tab" => "key.keyboard.tab",
        "Escape" => "key.keyboard.escape",
        "Enter" => "key.keyboard.enter",
        "Backspace" => "key.keyboard.backspace",
        "Slash" => "key.keyboard.slash",
        "Minus" => "key.keyboard.minus",
        "Equal" => "key.keyboard.equal",
        "Comma" => "key.keyboard.comma",
        "Period" => "key.keyboard.period",
        "Semicolon" => "key.keyboard.semicolon",
        "Quote" => "key.keyboard.apostrophe",
        "BracketLeft" => "key.keyboard.left.bracket",
        "BracketRight" => "key.keyboard.right.bracket",
        "Backslash" => "key.keyboard.backslash",
        "Backquote" => "key.keyboard.grave.accent",
        "IntlBackslash" => "key.keyboard.world.2",
        "CapsLock" => "key.keyboard.caps.lock",
        "ArrowUp" => "key.keyboard.up",
        "ArrowDown" => "key.keyboard.down",
        "ArrowLeft" => "key.keyboard.left",
        "ArrowRight" => "key.keyboard.right",
        "Insert" => "key.keyboard.insert",
        "Delete" => "key.keyboard.delete",
        "Home" => "key.keyboard.home",
        "End" => "key.keyboard.end",
        "PageUp" => "key.keyboard.page.up",
        "PageDown" => "key.keyboard.page.down",
        "Mouse0" => "key.mouse.left",
        "Mouse2" => "key.mouse.right",
        "Mouse1" => "key.mouse.middle",
        "Mouse3" => "key.mouse.4",
        "Mouse4" => "key.mouse.5",
        "None" => "key.keyboard.unknown",
        _ => return None,
    };
    Some(s.to_string())
}

fn key_value(k: &KeyBind, modern: bool) -> Option<String> {
    if modern {
        return glfw(&k.code);
    }
    // LWJGL 2 suit la disposition du clavier pour les lettres (Z sur AZERTY = touche Z)
    let ch = k.key.to_uppercase();
    if ch.len() == 1 && ch.chars().all(|c| c.is_ascii_alphabetic()) {
        return lwjgl2(&format!("Key{ch}")).map(|v| v.to_string());
    }
    lwjgl2(&k.code).map(|v| v.to_string())
}

/// `release_time` : date de sortie de la version (sert a choisir le format).
pub fn apply(game_dir: &Path, o: &GameOptions, release_time: &str) -> Result<()> {
    write(game_dir, o, release_time, false)
}

/// Seulement les touches (synchronisation a chaque lancement).
pub fn apply_keys(game_dir: &Path, o: &GameOptions, release_time: &str) -> Result<()> {
    write(game_dir, o, release_time, true)
}

fn write(game_dir: &Path, o: &GameOptions, release_time: &str, keys_only: bool) -> Result<()> {
    let modern_keys = release_time >= "2017-10-25"; // 17w43a (1.13)
    let lower_lang = release_time >= "2016-11-14"; // 1.11
    let path = game_dir.join("options.txt");
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let mut lines: Vec<(String, String)> = existing
        .lines()
        .filter_map(|l| l.split_once(':').map(|(k, v)| (k.to_string(), v.to_string())))
        .collect();
    let mut set = |k: &str, v: String| {
        if let Some(e) = lines.iter_mut().find(|(key, _)| key == k) {
            e.1 = v;
        } else {
            lines.push((k.to_string(), v));
        }
    };
    if !keys_only {
    set("guiScale", o.gui_scale.to_string());
    set("renderDistance", o.render_distance.to_string());
    set("maxFps", o.max_fps.to_string());
    set("enableVsync", o.vsync.to_string());
    set("fov", format!("{:.4}", (o.fov as f64 - 70.0) / 40.0));
    set("toggleSprint", o.toggle_sprint.to_string());
    set("toggleCrouch", o.toggle_crouch.to_string());
    set("autoJump", o.auto_jump.to_string());
    if o.french {
        set("lang", if lower_lang { "fr_fr".into() } else { "fr_FR".into() });
    }
    }
    for (id, k) in &o.keys {
        if let Some(v) = key_value(k, modern_keys) {
            set(&format!("key_{id}"), v);
        }
    }
    std::fs::create_dir_all(game_dir)?;
    let text: String = lines.iter().map(|(k, v)| format!("{k}:{v}\n")).collect();
    std::fs::write(path, text)?;
    Ok(())
}
