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

//! The corpus on disk: one file per named case, compared byte for byte with
//! the builders, rewritten only when HOSTILE_CORPUS=update.

use std::path::PathBuf;

fn dir_of(dir: &str) -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/hostile/corpus")).join(dir)
}

fn file_of(dir: &str, name: &str) -> PathBuf {
    dir_of(dir).join(format!("{name}.{dir}"))
}

pub fn compare(dir: &str, cases: &[(&'static str, Vec<u8>, super::Want)]) {
    let update = std::env::var("HOSTILE_CORPUS").is_ok_and(|v| v == "update");
    if update {
        std::fs::create_dir_all(dir_of(dir)).expect("corpus directory");
    }
    for (name, bytes, _) in cases {
        let p = file_of(dir, name);
        if update {
            std::fs::write(&p, bytes).expect("corpus file written");
            continue;
        }
        let on_disk = std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        assert!(on_disk == *bytes, "{} differs from its builder", p.display());
    }
}

/* Files in the corpus directory that no named case makes. */
pub fn extra(dir: &str, cases: &[(&'static str, Vec<u8>, super::Want)]) -> Vec<(String, Vec<u8>)> {
    let Ok(rd) = std::fs::read_dir(dir_of(dir)) else { return Vec::new() };
    let mut out: Vec<(String, Vec<u8>)> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| !cases.iter().any(|c| file_of(dir, c.0) == *p))
        .map(|p| (p.display().to_string(), std::fs::read(&p).expect("corpus file")))
        .collect();
    out.sort();
    out
}
