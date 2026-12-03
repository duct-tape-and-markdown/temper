//! The tree stays flat: `src/` is a flat module list, so a `.rs` file below its top
//! level is a module directory, and the suite fails naming its path. A directory that
//! holds no `.rs` — an asset a module embeds, like `bundled_reference/` — splits no
//! module and passes.

use std::path::{Path, PathBuf};

/// Every `.rs` file under `root` that sits below its top level, relative to `root`.
fn nested_rs_files(root: &Path) -> Vec<PathBuf> {
    let mut nested: Vec<PathBuf> = walkdir::WalkDir::new(root)
        .min_depth(2)
        .into_iter()
        .map(|entry| entry.expect("a readable entry under the walked tree"))
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "rs"))
        .map(|entry| {
            entry
                .path()
                .strip_prefix(root)
                .expect("a walked path sits under its root")
                .to_path_buf()
        })
        .collect();
    nested.sort();
    nested
}

#[test]
fn no_rs_file_sits_below_the_top_level_of_src() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    // Vacuity pin: a mis-resolved root walks nothing and would pass over zero modules.
    assert!(
        src.join("lib.rs").is_file(),
        "{} holds no lib.rs — the walked tree is not the crate's src/",
        src.display()
    );
    let nested = nested_rs_files(&src);
    assert!(
        nested.is_empty(),
        "src/ is a flat module list; a split lands as a new flat module, but these \
         .rs files sit below its top level: {}",
        nested
            .iter()
            .map(|path| format!("src/{}", path.display()))
            .collect::<Vec<_>>()
            .join(", ")
    );
}

/// The walk the pin rides names a nested module and passes an embedded asset
/// directory, so a green pin is the tree's verdict and not a blind walk's.
#[test]
fn the_flat_tree_walk_names_a_nested_module_and_passes_an_asset_directory() {
    let root = tempfile::tempdir().unwrap();
    let src = root.path();
    std::fs::write(src.join("lib.rs"), "").unwrap();
    std::fs::create_dir_all(src.join("bundled_reference")).unwrap();
    std::fs::write(src.join("bundled_reference/SKILL.md"), "# asset\n").unwrap();
    assert!(nested_rs_files(src).is_empty());

    std::fs::create_dir_all(src.join("split")).unwrap();
    std::fs::write(src.join("split/inner.rs"), "").unwrap();
    assert_eq!(nested_rs_files(src), vec![PathBuf::from("split/inner.rs")]);
}
