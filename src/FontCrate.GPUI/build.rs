fn main() {
    println!("cargo:rustc-cfg=fontcrate_gpui");
    println!("cargo:rustc-check-cfg=cfg(fontcrate_gpui)");
    println!("cargo:rerun-if-changed=../FontCrate.Slint/assets");
    println!("cargo:rerun-if-changed=FontCrate.rc");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("FontCrate.rc", embed_resource::NONE)
            .manifest_required()
            .unwrap();
    }
}
