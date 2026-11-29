// build.rs - Script di build Tauri con supporto opzionale a credenziali locali gitignored
use std::fs;
use std::path::Path;

/// Codifica in Base64 standard i byte di un file JSON locale (zero dipendenze in build.rs)
fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn main() {
    // Se lo sviluppatore ha inserito un file locale gitignored `gdrive_local_defaults.json`
    // in `src-tauri/`, lo iniettiamo a compile-time solo nella sua build locale (mai su GitHub).
    let local_defaults = Path::new("gdrive_local_defaults.json");
    println!("cargo:rerun-if-changed=gdrive_local_defaults.json");
    if let Ok(bytes) = fs::read(local_defaults) {
        if !bytes.is_empty() {
            println!("cargo:rustc-env=BLAS_GDRIVE_DEFAULTS_B64={}", encode_base64(&bytes));
        }
    }
    tauri_build::build();
}
