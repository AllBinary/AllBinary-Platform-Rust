// Generates the module tree for the generated Rust sources.
// Each Java package directory becomes a module and each .rs file becomes a module with the class name.
// The library sources and the dependency sources are merged into one tree because the generated code uses crate:: paths for both.
// Dependency source directories are separated with ; in ALLBINARY_RUST_DEPENDENCY_SOURCE_PATHS.
//
// Extern library crate (ALLBINARY_RUST_EXTERN_CRATE, e.g. the SWT crate): instead of merging and type checking all of its sources again
// (SWT alone is 285k lines; every crate that merged it needed about 4 GB of rustc memory), the crate links its compiled rlib
// (ALLBINARY_RUST_EXTERN_RLIB_DIR, unpacked from the dependency jar META-INF/rust by maven-dependency-plugin). Its source directories
// (ALLBINARY_RUST_EXTERN_SOURCE_PATHS: the library and every dependency source directory it merged) are not merged here; at the crate
// root and in every module of this crate that the library has too, `pub use ::<crate>::<module path>::*;` makes the library modules and
// classes reachable through the same crate:: paths (the last extern path is the library's own source directory). A class of this crate
// that the library itself has is used from the library, so each library class has one Rust type (the real SWT Display, not the SWTStub
// Display of a later dependency directory); a copy of a shared dependency class (TsUtil) stays in this crate as before.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const DEPENDENCY_SOURCE_PATHS: &str = "ALLBINARY_RUST_DEPENDENCY_SOURCE_PATHS";
const EXTERN_CRATE: &str = "ALLBINARY_RUST_EXTERN_CRATE";
const EXTERN_RLIB_DIR: &str = "ALLBINARY_RUST_EXTERN_RLIB_DIR";
const EXTERN_SOURCE_PATHS: &str = "ALLBINARY_RUST_EXTERN_SOURCE_PATHS";

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "box", "break", "const", "continue", "dyn", "else", "enum", "extern", "false", "fn", "for", "gen",
    "if", "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut", "pub", "ref", "return", "static", "struct",
    "trait", "true", "try", "type", "typeof", "unsafe", "use", "where", "while", "yield", "abstract", "become", "do", "final",
    "override", "priv", "unsized", "virtual",
];

#[derive(Default)]
struct ModuleTree {
    children: BTreeMap<String, ModuleTree>,
    files: BTreeMap<String, PathBuf>,
}

fn add_sources(tree: &mut ModuleTree, dir: &Path, report: bool) {
    let mut entries: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(entries) => entries.filter_map(|entry| entry.ok().map(|entry| entry.path())).collect(),
        Err(error) => {
            println!("cargo:warning=Could not read Rust source directory {}: {}", dir.display(), error);
            return;
        }
    };
    entries.sort();
    for path in entries {
        let name = match path.file_stem() {
            Some(name) => name.to_string_lossy().to_string(),
            None => continue,
        };
        if path.is_dir() {
            add_sources(tree.children.entry(name).or_default(), &path, report);
        } else if path.extension().map_or(false, |extension| extension == "rs") {
            if let Some(existing) = tree.files.insert(name, path.clone()) {
                if report {
                    println!("cargo:warning=Rust module {} replaces {}", path.display(), existing.display());
                }
            }
        }
    }
}

// Drops the classes of this crate that the extern library has: every class of the library's own source directory (the last extern path)
// and every class whose file is the same as the library's copy (ABHashtable of a shared log library), so the types are the library's.
// A different copy of a shared dependency class (a fuller TsUtil) stays in this crate like before (the later directory replaces).
fn remove_extern_files(tree: &mut ModuleTree, extern_tree: &ModuleTree, extern_own_tree: Option<&ModuleTree>, crate_name: &str) {
    let names: Vec<String> = tree.files.keys().filter(|name| extern_tree.files.contains_key(*name)).cloned().collect();
    for name in names {
        let own = extern_own_tree.map_or(false, |own_tree| own_tree.files.contains_key(&name));
        let same = fs::read(&tree.files[&name]).ok().map_or(false, |local| fs::read(&extern_tree.files[&name]).ok().map_or(false, |library| local == library));
        if own || same {
            if let Some(path) = tree.files.remove(&name) {
                println!("cargo:warning=Rust module {} is used from the extern crate {}", path.display(), crate_name);
            }
        } else {
            println!("cargo:warning=Rust module {} differs from the copy in the extern crate {} and stays in this crate", tree.files[&name].display(), crate_name);
        }
    }
    for (name, child) in tree.children.iter_mut() {
        if let Some(extern_child) = extern_tree.children.get(name) {
            remove_extern_files(child, extern_child, extern_own_tree.and_then(|own_tree| own_tree.children.get(name)), crate_name);
        }
    }
}

fn identifier(name: &str) -> String {
    if KEYWORDS.contains(&name) {
        format!("r#{}", name)
    } else {
        name.to_string()
    }
}

fn is_empty(tree: &ModuleTree) -> bool {
    tree.files.is_empty() && tree.children.values().all(is_empty)
}

fn write_tree(tree: &ModuleTree, extern_tree: Option<&ModuleTree>, extern_path: &str, indent: usize, output: &mut String) {
    let spaces = "    ".repeat(indent);
    if extern_tree.is_some() {
        output.push_str(&format!("{}pub use {}::*;\n", spaces, extern_path));
    }
    for (name, path) in &tree.files {
        let path = path.to_string_lossy().replace('\\', "/");
        output.push_str(&format!("{}#[path = {:?}]\n{}pub mod {};\n{}pub use self::{}::*;\n", spaces, path, spaces, identifier(name), spaces, identifier(name)));
    }
    for (name, child) in &tree.children {
        if is_empty(child) {
            continue;
        }
        let extern_child = extern_tree.and_then(|extern_tree| extern_tree.children.get(name)).filter(|extern_child| !is_empty(extern_child));
        output.push_str(&format!("{}pub mod {} {{\n", spaces, identifier(name)));
        write_tree(child, extern_child, &format!("{}::{}", extern_path, identifier(name)), indent + 1, output);
        output.push_str(&format!("{}}}\n", spaces));
    }
}

fn normalized(path: &str) -> String {
    path.trim().replace('\\', "/").trim_end_matches('/').to_lowercase()
}

fn paths_of(variable: &str) -> Vec<String> {
    println!("cargo:rerun-if-env-changed={}", variable);
    env::var(variable).unwrap_or_default().split(';').map(str::trim).filter(|path| !path.is_empty()).map(String::from).collect()
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    // The crate's own sources are added last so they replace dependency copies of the same module, like Java's own classes win over the classpath
    let own_source_dir = manifest_dir.join("src").join("main").join("java");

    println!("cargo:rerun-if-env-changed={}", EXTERN_CRATE);
    println!("cargo:rerun-if-env-changed={}", EXTERN_RLIB_DIR);
    let extern_crate = env::var(EXTERN_CRATE).unwrap_or_default().trim().to_string();
    let mut extern_dirs: BTreeSet<String> = BTreeSet::new();
    let mut extern_tree = ModuleTree::default();
    // The extern library's own classes (the last ALLBINARY_RUST_EXTERN_SOURCE_PATHS entry)
    let mut extern_own_tree = ModuleTree::default();
    if !extern_crate.is_empty() {
        let rlib_dir = PathBuf::from(env::var(EXTERN_RLIB_DIR).expect("ALLBINARY_RUST_EXTERN_RLIB_DIR is needed with ALLBINARY_RUST_EXTERN_CRATE"));
        let rlib = rlib_dir.join(format!("lib{}.rlib", extern_crate));
        if !rlib.is_file() {
            panic!("The extern crate rlib {} does not exist (the dependency jar META-INF/rust is unpacked by maven-dependency-plugin)", rlib.display());
        }
        println!("cargo:rerun-if-changed={}", rlib.display());
        // all= (not crate=): crates that link this library find the extern crate as a transitive dependency only through dependency/all paths
        println!("cargo:rustc-link-search=all={}", rlib_dir.display());
        let extern_paths = paths_of(EXTERN_SOURCE_PATHS);
        for (index, path) in extern_paths.iter().enumerate() {
            let dir = PathBuf::from(path);
            if dir.is_dir() {
                add_sources(&mut extern_tree, &dir, false);
                if index + 1 == extern_paths.len() {
                    add_sources(&mut extern_own_tree, &dir, false);
                }
            } else {
                println!("cargo:warning=Rust extern crate source directory does not exist: {}", dir.display());
            }
            extern_dirs.insert(normalized(path));
        }
    }

    let mut source_dirs: Vec<PathBuf> = Vec::new();
    for path in paths_of(DEPENDENCY_SOURCE_PATHS) {
        if extern_dirs.contains(&normalized(&path)) {
            continue;
        }
        let dir = PathBuf::from(&path);
        if dir.is_dir() {
            source_dirs.push(dir);
        } else {
            println!("cargo:warning=Rust dependency source directory does not exist: {}", dir.display());
        }
    }

    source_dirs.push(own_source_dir);

    let mut tree = ModuleTree::default();
    for dir in &source_dirs {
        println!("cargo:rerun-if-changed={}", dir.display());
        add_sources(&mut tree, dir, true);
    }

    let mut output = String::from("// Generated by build.rs from the Java package directories\n");
    if extern_crate.is_empty() {
        write_tree(&tree, None, "", 0, &mut output);
    } else {
        remove_extern_files(&mut tree, &extern_tree, Some(&extern_own_tree), &extern_crate);
        output.push_str(&format!("extern crate {};\n", extern_crate));
        write_tree(&tree, Some(&extern_tree), &format!("::{}", extern_crate), 0, &mut output);
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    fs::write(out_dir.join("modules.rs"), output).expect("write modules.rs");
}
