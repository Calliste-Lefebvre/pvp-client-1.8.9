use std::path::Path;

fn main() {
    // Le mod PvP Client est integre au launcher s'il a ete compile avant (voir le workflow GitHub).
    println!("cargo::rustc-check-cfg=cfg(has_pvp_mod)");
    println!("cargo:rerun-if-changed=resources/pvpclient.jar");
    let jar = Path::new("resources/pvpclient.jar");
    if jar.exists() {
        println!("cargo:rustc-cfg=has_pvp_mod");
    }
    tauri_build::build()
}
