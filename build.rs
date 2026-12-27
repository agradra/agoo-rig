use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .expect("Failed to read assets/icons directory")
        .map(|e| e.expect("Failed to read directory entry"))
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out);
        } else if path.is_file() {
            let rel = path
                .strip_prefix(root)
                .expect("Failed to strip prefix")
                .to_string_lossy()
                .replace('\\', "/");
            out.push((rel, path));
        }
    }
}

fn fnv1a_update(mut hash: u64, bytes: &[u8]) -> u64 {
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let icons_root = manifest_dir.join("assets").join("icons");

    println!("cargo:rerun-if-changed={}", icons_root.display());

    let mut files = Vec::new();
    collect_files(&icons_root, &icons_root, &mut files);

    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for (rel, abs_path) in &files {
        let data = fs::read(abs_path).expect("Failed to read icon file for hashing");
        hash = fnv1a_update(hash, rel.as_bytes());
        hash = fnv1a_update(hash, &[0u8]);
        hash = fnv1a_update(hash, &data);
    }
    let icons_hash = format!("{hash:016x}");
    let icons_hash_short = &icons_hash[..12];

    let mut code = format!("pub const ICONS_HASH: &str = {icons_hash_short:?};\n");
    code.push_str("pub static EMBEDDED_ICONS: &[(&str, &[u8])] = &[\n");
    for (rel, abs_path) in &files {
        println!("cargo:rerun-if-changed={}", abs_path.display());
        let abs_str = abs_path.to_string_lossy().replace('\\', "/");
        code.push_str(&format!(
            "    ({rel:?}, include_bytes!({abs_str:?})),\n"
        ));
    }
    code.push_str("];\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(out_dir.join("embedded_icons.rs"), code)
        .expect("Failed to write embedded_icons.rs");
}
