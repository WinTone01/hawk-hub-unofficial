//! Windows'ta exe'ye uygulama simgesini ve sürüm bilgisini gömer.

fn main() {
    println!("cargo:rerun-if-changed=../packaging/hawk-hub.ico");
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../packaging/hawk-hub.ico")
            .set("ProductName", "Hawk Hub Unofficial")
            .set("FileDescription", "Hawk Hub Unofficial");
        if let Err(e) = res.compile() {
            println!("cargo:warning=simge gömülemedi: {e}");
        }
    }
}
