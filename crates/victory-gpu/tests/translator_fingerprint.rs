#[allow(dead_code)]
#[path = "../build.rs"]
mod build_script;

use build_script::{TEST_ONLY_EMIT_FILES, translator_fingerprint};

#[test]
fn only_runtime_inputs_invalidate_the_translator_cache() {
    let tmp = tempfile::tempdir().unwrap();
    let here = tmp.path().join("crates/victory-gpu");
    let emit = tmp.path().join("crates/victory-shader/src/emit");
    std::fs::create_dir_all(&here).unwrap();
    std::fs::create_dir_all(&emit).unwrap();

    let production = emit.join("lower.rs");
    std::fs::write(&production, "// emitter\n").unwrap();
    let baseline = translator_fingerprint(&here);
    for name in TEST_ONLY_EMIT_FILES {
        std::fs::write(emit.join(name), "// changed test\n").unwrap();
        assert_eq!(translator_fingerprint(&here), baseline, "{name}");
    }

    std::fs::write(&production, "// changed emitter\n").unwrap();
    let changed = translator_fingerprint(&here);
    assert_ne!(changed, baseline);

    std::fs::write(tmp.path().join("Cargo.lock"), "# changed dependencies\n").unwrap();
    assert_ne!(translator_fingerprint(&here), changed);
}

#[test]
fn ignored_files_are_declared_as_test_only_modules() {
    let source = include_str!("../../victory-shader/src/emit/mod.rs");
    for file in TEST_ONLY_EMIT_FILES {
        let module = file.strip_suffix(".rs").unwrap();
        let declaration = format!("mod {module};");
        assert!(
            source.lines().zip(source.lines().skip(1)).any(|(cfg, decl)| {
                decl == declaration && matches!(cfg, "#[cfg(test)]" | "#[cfg(all(test, windows))]")
            }),
            "remove {file} from the fingerprint exclusions if it can be compiled outside tests"
        );
    }
}
