use std::{
    env, fs,
    path::{Path, PathBuf},
};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let assets_root = manifest_dir.join("../../assets");
    println!("cargo:rerun-if-changed=../../assets");

    let mut entries = Vec::new();
    if assets_root.is_dir() {
        collect_files(
            &assets_root,
            &assets_root,
            "",
            "/../../assets/",
            &mut entries,
        );
    }

    let pkg_root = manifest_dir.join("vercel-pkg");
    println!("cargo:rerun-if-changed=vercel-pkg");
    if pkg_root.is_dir() {
        collect_files(&pkg_root, &pkg_root, "pkg/", "/vercel-pkg/", &mut entries);
    }

    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let mut code = String::from(
        "pub fn get(path: &str) -> Option<(&'static str, &'static [u8])> {\n    match path {\n",
    );
    for (rel_posix, inc_rel, mime) in &entries {
        let escaped_key = rel_posix.escape_default();
        let escaped_inc = inc_rel.escape_default();
        code.push_str(&format!(
            "        \"{escaped_key}\" => Some((\"{mime}\", include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"{escaped_inc}\")))),\n"
        ));
    }
    code.push_str("        _ => None,\n    }\n}\n");

    fs::write(out_dir.join("embedded_assets.rs"), code).expect("write embedded_assets.rs");
}

fn collect_files(
    root: &Path,
    dir: &Path,
    key_prefix: &str,
    inc_prefix: &str,
    out: &mut Vec<(String, String, &'static str)>,
) {
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    for entry in read_dir.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            println!("cargo:rerun-if-changed={}", path.display());
            collect_files(root, &path, key_prefix, inc_prefix, out);
        } else if path.is_file() {
            println!("cargo:rerun-if-changed={}", path.display());
            let Ok(rel) = path.strip_prefix(root) else {
                continue;
            };
            let rel_posix = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/");
            out.push((
                format!("{key_prefix}{rel_posix}"),
                format!("{inc_prefix}{rel_posix}"),
                mime_for(&path),
            ));
        }
    }
}

fn mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "application/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        Some("ico") => "image/x-icon",
        _ => "application/octet-stream",
    }
}
