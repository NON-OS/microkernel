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

//! The capsule pieces a kernel built with nonos-capsule-blobs links: every
//! object in NONOS_CAPSULE_BLOBS, as tools/nonos-capsule-blobs makes them.
//! With the variable unset nothing is added, and the link fails on the first
//! piece the kernel names that no object defines, which is the point.

use std::env;
use std::path::Path;

pub(crate) fn link() {
    if env::var_os("CARGO_FEATURE_NONOS_CAPSULE_BLOBS").is_none() {
        return;
    }
    println!("cargo:rerun-if-env-changed=NONOS_CAPSULE_BLOBS");
    let Some(dir) = env::var_os("NONOS_CAPSULE_BLOBS") else {
        println!(
            "cargo:warning=nonos-capsule-blobs without NONOS_CAPSULE_BLOBS: no piece is linked"
        );
        return;
    };
    let dir = Path::new(&dir);
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut objects: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("NONOS_CAPSULE_BLOBS {}: {e}", dir.display()))
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "o"))
        .collect();
    objects.sort();
    for o in objects {
        println!("cargo:rustc-link-arg={}", o.display());
    }
}
