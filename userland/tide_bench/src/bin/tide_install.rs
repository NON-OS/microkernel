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
//! tide-install URL DIR: the explicit action that puts a model file on
//! this machine. It fetches URL (any scheme curl reads, file:// included)
//! into DIR, and keeps the file only when its length and SHA-256 are a
//! file of the signed model set (MODELS.md, `catalogue`), under the name
//! the set gives it; anything else is deleted and refused. Nothing is ever
//! fetched but by running this.

use std::path::{Path, PathBuf};
use std::process::Command;
use tide_bench::records::file_sha256;
use tide_engine::catalogue::MODELS;

fn fail(why: String) -> ! {
    eprintln!("tide-install: {why}");
    std::process::exit(1)
}

/// The partial file removed; a failure to is said, not passed over.
fn remove(partial: &Path) {
    if let Err(e) = std::fs::remove_file(partial) {
        eprintln!("tide-install: {}: {e}", partial.display());
    }
}

fn hex(d: &[u8]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// The fetched file kept under its set name, or why not.
fn keep(partial: &Path, dir: &Path) -> Result<PathBuf, String> {
    let digest = file_sha256(partial)?;
    let len = std::fs::metadata(partial).map_err(|e| format!("{}: {e}", partial.display()))?.len();
    let entry = MODELS
        .iter()
        .find(|e| e.digest() == Some(digest))
        .ok_or_else(|| format!("SHA-256 {} is no file of the signed set", hex(&digest)))?;
    if entry.bytes != len {
        return Err(format!("{}: {len} bytes, the set says {}", entry.file, entry.bytes));
    }
    let to = dir.join(entry.file);
    std::fs::rename(partial, &to).map_err(|e| format!("{}: {e}", to.display()))?;
    Ok(to)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [url, dir] = args.as_slice() else {
        eprintln!("usage: tide-install URL DIR");
        std::process::exit(2);
    };
    let dir = Path::new(dir);
    std::fs::create_dir_all(dir).unwrap_or_else(|e| fail(format!("{}: {e}", dir.display())));
    let partial = dir.join(format!(".tide-install-{}", std::process::id()));
    let fetched = Command::new("curl")
        .args(["--fail", "--location", "--silent", "--show-error", "--output"])
        .arg(&partial)
        .arg(url)
        .status()
        .unwrap_or_else(|e| fail(format!("curl: {e}")));
    if !fetched.success() {
        remove(&partial);
        fail(format!("{url}: the fetch failed ({fetched})"));
    }
    match keep(&partial, dir) {
        Ok(to) => println!("installed {}", to.display()),
        Err(why) => {
            remove(&partial);
            fail(why)
        }
    }
}
