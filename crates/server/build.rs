//! Embeds the built web UI (`web/dist/`, made by `scripts/build.sh` before the Rust crates) into
//! the binary, so `ctxm` is one file (ADR-009). Writes `$OUT_DIR/web_ui.rs`: a table of every
//! file of `web/dist/` by its URL path, each included with `include_bytes!`. Without a built UI
//! the table is empty and the server says so on `/` (a `cargo` run without `scripts/build.sh`).

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let dist = web_dist();
    println!("cargo:rerun-if-changed={}", dist.display());
    let mut files = Vec::new();
    if dist.is_dir() {
        collect(&dist, &dist, &mut files);
    } else {
        println!(
            "cargo:warning=web/dist is missing: this ctxm serves no web UI; run scripts/build.sh"
        );
    }
    files.sort();
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    fs::write(out.join("web_ui.rs"), table(&files)).expect("OUT_DIR is writable");
}

fn web_dist() -> PathBuf {
    let manifest = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("cargo sets it"));
    manifest.join("../../web/dist")
}

/// Every file below `folder` as (URL path, absolute file path).
fn collect(root: &Path, folder: &Path, files: &mut Vec<(String, PathBuf)>) {
    for entry in fs::read_dir(folder).expect("web/dist is readable") {
        let path = entry.expect("a folder entry").path();
        if path.is_dir() {
            collect(root, &path, files);
            continue;
        }
        let relative = path.strip_prefix(root).expect("below web/dist");
        let url = format!("/{}", relative.to_string_lossy().replace('\\', "/"));
        files.push((url, fs::canonicalize(&path).expect("a real file")));
    }
}

fn table(files: &[(String, PathBuf)]) -> String {
    let mut text = String::from("/// The built web UI: URL path and bytes.\n");
    text.push_str("pub static FILES: &[(&str, &[u8])] = &[\n");
    for (url, path) in files {
        let _ = writeln!(text, "    ({url:?}, include_bytes!({path:?})),");
    }
    text.push_str("];\n");
    text
}
