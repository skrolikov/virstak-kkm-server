fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=installer/icon.ico");
        println!("cargo:rerun-if-changed=installer/windows.manifest");
        let mut res = winres::WindowsResource::new();
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu")
            && std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86")
        {
            res.set_windres_path("i686-w64-mingw32-windres");
        }
        res.set_icon("installer/icon.ico");
        // ComCtl32 v6 — иначе TaskDialogIndirect и прочие API common-controls-v6 не резолвятся
        res.set_manifest_file("installer/windows.manifest");
        if let Err(e) = res.compile() {
            panic!("winres: {e}");
        }
    }
}
