//! The evaluator stays outside the world (specification, section 2).
//!
//! No crate of the world may depend on closure-hinde or name it in its source.
//! If one did, a run could read a status while it is going, and the world would
//! hold a verdict on itself (Invariant 6).

use std::path::Path;

const WORLD: [&str; 3] = ["closure-kernel", "closure-runtime", "closure-server"];

fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs" || e == "toml") {
            out.push(path);
        }
    }
}

#[test]
fn no_world_crate_depends_on_the_evaluator() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for name in WORLD {
        let root = crates.join(name);
        assert!(
            root.join("Cargo.toml").is_file(),
            "{name} is not where it was"
        );
        let mut found = Vec::new();
        files(&root, &mut found);
        for file in found {
            let text = std::fs::read_to_string(&file).unwrap_or_default();
            assert!(
                !text.contains("closure-hinde") && !text.contains("closure_hinde"),
                "{} names the evaluator",
                file.display()
            );
        }
    }
}
