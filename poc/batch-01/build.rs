fn main() {
    let renderers = [
        ("CARGO_FEATURE_RENDERER_SOFTWARE", "software"),
        ("CARGO_FEATURE_RENDERER_SKIA_SOFTWARE", "skia-software"),
        ("CARGO_FEATURE_RENDERER_SKIA", "skia"),
        ("CARGO_FEATURE_RENDERER_FEMTOVG", "femtovg"),
    ];
    let selected: Vec<_> = renderers
        .iter()
        .filter(|(key, _)| std::env::var_os(key).is_some())
        .collect();
    assert_eq!(
        selected.len(),
        1,
        "enable exactly one renderer-* Cargo feature"
    );
    println!("cargo:rustc-env=POC_RENDERER={}", selected[0].1);
    println!("cargo:rustc-env=POC_SLINT_VERSION=1.19.1");
    println!(
        "cargo:rustc-env=POC_CARGO_FEATURES=renderer-{}",
        selected[0].1
    );
    println!("cargo:rerun-if-changed=ui/main.slint");
    println!("cargo:rerun-if-changed=ui/dock.slint");
    println!("cargo:rerun-if-changed=ui/top_host.slint");
    println!("cargo:rerun-if-changed=ui/orb.slint");
    println!("cargo:rerun-if-changed=ui/island.slint");
    println!("cargo:rerun-if-changed=ui/hub.slint");
    println!("cargo:rerun-if-changed=ui/settings.slint");
    println!("cargo:rerun-if-changed=app.manifest");

    slint_build::compile("ui/main.slint").expect("compile Slint POC UI");
    let mut resource = winres::WindowsResource::new();
    resource.set_manifest_file("app.manifest");
    resource.compile().expect("embed per-monitor DPI manifest");
}
