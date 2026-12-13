// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! A shipped Rust run, laid out as an app `nonos dev build` builds on NONOS
//! (`docs/using/build-an-app.md`): the code of its package tree, a manifest
//! that needs only `run`, the Cargo files of the Rust template of
//! `userland/nonos_dev/templates/rust/` with no dependencies and their lock,
//! so it builds offline. What the app needs beyond `run` is for its developer
//! to add; the forge grants nothing. Where it came from is said only in the
//! description it suggests for the store listing.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::cargo::{depends, package_name, PACKAGE};

/// The NONOS target of the Rust template, as `.cargo/config.toml`.
const CARGO_CONFIG: &str = include_str!("../../../nonos_dev/templates/rust/cargo-config.toml");

const VERSION: &str = "version = \"0.1.0\"\n";
const EDITION: &str = "edition = \"2021\"\n";

/// An app made from a shipped run: its folder, and the description it
/// suggests for the store listing.
#[derive(Debug, PartialEq, Eq)]
pub struct Exported {
    pub folder: PathBuf,
    pub description: String,
}

/// Lays out the shipped run in `run` as the app `name` in `out`, a folder
/// that must not exist yet.
pub fn export(run: &Path, out: &Path, name: &str) -> Result<Exported, String> {
    let named = (1..=32).contains(&name.len())
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !named {
        return Err(format!("{name}: an app name is 1 to 32 lower-case letters, digits and -"));
    }
    let manifest = fs::read_to_string(run.join("package/MANIFEST.json"))
        .map_err(|e| format!("{}: no shipped package ({e})", run.display()))?;
    let manifest: Value = serde_json::from_str(&manifest).map_err(|e| e.to_string())?;
    let field = |k: &str| manifest[k].as_str().unwrap_or_default().to_string();
    let tree = run.join("package/tree");
    let cargo = fs::read_to_string(tree.join("Cargo.toml")).unwrap_or_default();
    if cargo.is_empty() || !tree.join("src/main.rs").is_file() {
        return Err("only a Rust program, Cargo.toml and src/main.rs, builds on NONOS".into());
    }
    if let Some(table) = depends(&cargo) {
        return Err(format!("Cargo.toml [{table}] names crates; an app builds offline"));
    }
    fs::create_dir_all(out.parent().unwrap_or(Path::new(".")))
        .and_then(|()| fs::create_dir(out))
        .map_err(|e| format!("{}: {e}", out.display()))?;
    copy(&tree.join("src"), &out.join("src")).map_err(|e| e.to_string())?;
    // The code of a library names it by the crate name it was built under.
    let lib = match (tree.join("src/lib.rs").is_file(), package_name(&cargo)) {
        (true, Some(was)) => format!("\n[lib]\nname = \"{}\"\n", was.replace('-', "_")),
        _ => String::new(),
    };
    let files = [
        ("app.manifest", format!("name: {name}\nlanguage: rust\nneeds: run\n")),
        ("Cargo.toml", format!("{PACKAGE}name = \"{name}\"\n{VERSION}{EDITION}{lib}")),
        ("Cargo.lock", format!("version = 3\n\n[[package]]\nname = \"{name}\"\n{VERSION}")),
        (".cargo/config.toml", CARGO_CONFIG.to_string()),
    ];
    for (path, text) in files {
        let to = out.join(path);
        fs::create_dir_all(to.parent().unwrap_or(out)).map_err(|e| e.to_string())?;
        fs::write(&to, text).map_err(|e| e.to_string())?;
    }
    let description = format!(
        "Built by the NONOS forge from sealed tests its developer approved (seal root {}); package {}.",
        field("seal_root"),
        field("package")
    );
    Ok(Exported { folder: out.to_path_buf(), description })
}

/// `from` copied into `to`, every folder and file below it.
fn copy(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let (entry, ty) = entry.and_then(|e| e.file_type().map(|t| (e, t)))?;
        let next = to.join(entry.file_name());
        if ty.is_dir() {
            copy(&entry.path(), &next)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), next)?;
        }
    }
    Ok(())
}
