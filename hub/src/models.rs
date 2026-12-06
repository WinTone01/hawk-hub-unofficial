//! Hawk'ın resmî HM220 3D modelleri. Dosyalar Hawk'a ait olduğu için depoda yer almaz:
//! ilk açılışta Hawk Hub'ın sitesinden indirilir ve kullanıcının önbellek dizinine kaydedilir.

use std::io::Read;
use std::path::PathBuf;

use mouse3d::{Model, Variant};

/// Model önbelleği. `HAWK_HUB_MODELS` ile değiştirilebilir.
pub fn cache_dir() -> PathBuf {
    if let Some(p) = std::env::var_os("HAWK_HUB_MODELS") {
        return PathBuf::from(p);
    }
    #[cfg(windows)]
    let base = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(windows))]
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")));
    base.unwrap_or_else(std::env::temp_dir).join("hawk-hub").join("models")
}

pub fn path(v: Variant) -> PathBuf {
    cache_dir().join(v.file_name())
}

fn download(v: Variant) -> Result<Vec<u8>, String> {
    let mut resp = ureq::get(&v.url()).call().map_err(|e| format!("Model indirilemedi: {e}"))?;
    let mut bytes = Vec::new();
    resp.body_mut()
        .as_reader()
        .take(32 << 20)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Model indirilemedi: {e}"))?;
    if bytes.len() < 1024 || &bytes[..4] != b"glTF" {
        return Err("Sunucudan geçerli bir model gelmedi".into());
    }
    let dir = cache_dir();
    let _ = std::fs::create_dir_all(&dir);
    let tmp = dir.join(format!("{}.part", v.file_name()));
    if std::fs::write(&tmp, &bytes).is_ok() {
        let _ = std::fs::rename(&tmp, path(v));
    }
    Ok(bytes)
}

/// Modeli önbellekten okur, yoksa indirir. Bloklar; arka planda çağrılmalı.
pub fn load(v: Variant) -> Result<Model, String> {
    let bytes = match std::fs::read(path(v)) {
        Ok(b) => b,
        Err(_) => download(v)?,
    };
    Model::from_glb(&bytes).or_else(|e| {
        // Bozuk önbellek: bir kez yeniden indir.
        let _ = std::fs::remove_file(path(v));
        Model::from_glb(&download(v)?).map_err(|e2| format!("Model okunamadı: {e} / {e2}"))
    })
}
