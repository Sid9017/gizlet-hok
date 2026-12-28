fn main() {
    println!("cargo:rerun-if-changed=assets/scene");
    println!("cargo:rerun-if-changed=assets/textures");
    println!("cargo:rerun-if-changed=assets/ui");
    println!("cargo:rerun-if-env-changed=GIZLET_RAYLIB_LIB");
    if let Some(path) =
        std::env::var_os("GIZLET_RAYLIB_LIB").filter(|_| cfg!(feature = "gizlet-os"))
    {
        println!("cargo:rustc-link-search=native={}", path.to_string_lossy());
    }
}
