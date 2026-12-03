//! Fingerprints the shader translator, so that cached translations
//! (`src/shader_cache.rs`) last until the translator itself changes and not
//! only until the next build of anything.

use std::path::{Path, PathBuf};

// These modules are gated by cfg(test) in victory-shader's emit/mod.rs.
// Keep the list limited to modules that cannot affect the release translator.
pub(crate) const TEST_ONLY_EMIT_FILES: &[&str] = &[
    "crosslane_tests.rs",
    "cube_lod_tests.rs",
    "diff_tests.rs",
    "filter3d_tests.rs",
    "folded_tests.rs",
    "intersect_tests.rs",
    "permlane_tests.rs",
    "probe_tests.rs",
    "size_tests.rs",
    "valu_tests.rs",
    "water_tiles_tests.rs",
    "waterfall_tests.rs",
    "wave64_tests.rs",
];

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.push(path);
        }
    }
}

pub(crate) fn translator_fingerprint(here: &Path) -> blake3::Hash {
    let crates = here.join("..");
    let root = crates.join("..");
    // The translator, what it is built from, and the form entries are kept in.
    let mut all = vec![
        crates.join("victory-shader/Cargo.toml"),
        here.join("src/shader_cache.rs"),
        root.join("Cargo.lock"),
        root.join("rust-toolchain.toml"),
    ];
    let source = crates.join("victory-shader/src");
    println!("cargo:rerun-if-changed={}", source.display());
    files(&source, &mut all);
    let emit = source.join("emit");
    all.retain(|path| {
        let test_only = path.parent() == Some(emit.as_path())
            && path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| TEST_ONLY_EMIT_FILES.contains(&name));
        !test_only
    });
    all.sort();
    let mut hash = blake3::Hasher::new();
    for path in &all {
        println!("cargo:rerun-if-changed={}", path.display());
        // Names and line endings as they are in every checkout.
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let bytes: Vec<u8> = std::fs::read(path).unwrap_or_default().into_iter().filter(|&b| b != 13).collect();
        hash.update(name.as_bytes());
        hash.update(&(bytes.len() as u64).to_le_bytes());
        hash.update(&bytes);
    }
    hash.finalize()
}

fn main() {
    let here = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    let fingerprint = translator_fingerprint(&here);
    println!("cargo:rerun-if-changed=build.rs");
    // The build the F3 panel names: `VICTORY_BUILD_NAME` when set, else the
    // release tag it was built at (v2026.11.28.03), with the commits since
    // when it was built later (v2026.11.28.03-290), else the commit.
    println!("cargo:rerun-if-env-changed=VICTORY_BUILD_NAME");
    let git = |args: &[&str]| {
        std::process::Command::new("git")
            .args(args)
            .current_dir(&here)
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .filter(|s| !s.is_empty())
    };
    for path in ["HEAD", "logs/HEAD", "packed-refs", "refs/tags"] {
        if let Some(p) = git(&["rev-parse", "--path-format=absolute", "--git-path", path]) {
            println!("cargo:rerun-if-changed={p}");
        }
    }
    let build = std::env::var("VICTORY_BUILD_NAME").ok().filter(|v| !v.trim().is_empty()).unwrap_or_else(|| {
        match git(&["describe", "--tags", "--match", "v20*", "--long", "HEAD"]) {
            // tag-commits-gHASH
            Some(d) => {
                let mut parts = d.rsplitn(3, '-');
                let (_, since, tag) = (parts.next(), parts.next().unwrap_or("0"), parts.next().unwrap_or(&d));
                if since == "0" { tag.to_owned() } else { format!("{tag}-{since}") }
            }
            None => git(&["rev-parse", "--short=8", "HEAD"]).unwrap_or_else(|| "unknown".to_owned()),
        }
    });
    println!("cargo:rustc-env=VICTORY_BUILD={build}");
    println!("cargo:rustc-env=VICTORY_TRANSLATOR={}", fingerprint.to_hex());
}
