//! Puts every file in `monitors/` and `monitors/families/` into the program, so a new model needs a new file and no code.

use std::fmt::Write;
use std::path::Path;
use std::{env, fs};

fn main() {
    let folder = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../monitors");
    list_files(&folder, "monitors.rs");
    list_files(&folder.join("families"), "families.rs");
}

fn list_files(folder: &Path, output: &str) {
    println!("cargo:rerun-if-changed={}", folder.display());
    let entries = fs::read_dir(folder).expect("a folder with monitors is missing").map(|entry| entry.unwrap().path());
    let mut files: Vec<_> = entries.filter(|path| path.extension().is_some_and(|ending| ending == "toml")).collect();
    files.sort();
    let mut list = String::from("const FILES: &[&str] = &[\n");
    for file in files {
        println!("cargo:rerun-if-changed={}", file.display());
        writeln!(list, "    include_str!({:?}),", file.display().to_string()).unwrap();
    }
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join(output), list + "];\n").unwrap();
}
