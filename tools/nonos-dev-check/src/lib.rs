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

//! An app folder read from the host disk as the Terminal reads it from the
//! store: app.manifest, and every file but out/ and target/ by its path in
//! the folder, in name order. Then nonos_dev::check_build, the code
//! `nonos dev build` runs, so what this says is what the machine will say.

mod import;

pub use import::{check_import, key_id, Importable};

use std::fs;
use std::path::Path;

use nonos_dev::{check_build, is_source, too_large, Checked, SOURCES_MAX};

/// The folder `dir` checked as the app named by its last part.
pub fn check_dir(dir: &Path) -> Result<Checked, String> {
    let name = dir.file_name().and_then(|n| n.to_str()).unwrap_or("");
    let text = fs::read(dir.join("app.manifest"))
        .map_err(|_| format!("nonos dev build: {name}/app.manifest cannot be read"))?;
    let mut files = Vec::new();
    walk(dir, "", name, &mut files, &mut 0)?;
    files.sort();
    let refs: Vec<(&str, &[u8])> = files.iter().map(|(p, b)| (p.as_str(), b.as_slice())).collect();
    check_build(name, &text, &refs)
}

fn walk(
    dir: &Path,
    at: &str,
    name: &str,
    out: &mut Vec<(String, Vec<u8>)>,
    total: &mut usize,
) -> Result<(), String> {
    let unread = |rel: &str| format!("nonos dev build: {name}/{rel} cannot be read");
    for e in fs::read_dir(dir.join(at)).map_err(|_| unread(at))? {
        let e = e.map_err(|_| unread(at))?;
        let leaf = e.file_name().into_string().map_err(|_| unread(at))?;
        let rel = if at.is_empty() { leaf } else { format!("{at}/{leaf}") };
        if !is_source(&rel) {
            continue;
        }
        if e.file_type().map_err(|_| unread(&rel))?.is_dir() {
            walk(dir, &rel, name, out, total)?;
            continue;
        }
        let bytes = fs::read(e.path()).map_err(|_| unread(&rel))?;
        *total += bytes.len();
        if *total > SOURCES_MAX {
            return Err(too_large(name));
        }
        out.push((rel, bytes));
    }
    Ok(())
}

/// The digest as the recipe file holds it.
pub fn hex(d: &[u8; 32]) -> String {
    nonos_dev::recipe_text(d)
}
