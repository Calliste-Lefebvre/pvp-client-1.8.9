use std::path::Path;

fn main() {
    // Le mod PvP Client est integre au launcher s'il a ete compile avant (voir le workflow GitHub).
    println!("cargo::rustc-check-cfg=cfg(has_pvp_mod)");
    println!("cargo::rustc-check-cfg=cfg(has_pvp_mod_1710)");
    println!("cargo:rerun-if-changed=resources/pvpclient.jar");
    println!("cargo:rerun-if-changed=resources/pvpclient-1.7.10.jar");
    if Path::new("resources/pvpclient.jar").exists() {
        println!("cargo:rustc-cfg=has_pvp_mod");
    }
    if Path::new("resources/pvpclient-1.7.10.jar").exists() {
        println!("cargo:rustc-cfg=has_pvp_mod_1710");
    }
    tauri_build::build()
}
