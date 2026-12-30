fn main() {
    println!("cargo:rustc-check-cfg=cfg(fontcrate_gpui)");
    println!("cargo:rustc-env=SLINT_EMBED_RESOURCES=true");
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=FontCrate.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("FontCrate.rc", embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}
