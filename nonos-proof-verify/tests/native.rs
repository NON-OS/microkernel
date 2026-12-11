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

//! A capsule under a v5 trailer: the path folded natively, bound to its
//! slot, with no STARK, and what a v1 path of the same siblings is now.

mod common;

use common::*;

#[test]
fn a_capsule_under_a_development_root_is_native_and_never_a_release() {
    let base = [
        "capsule",
        "--root",
        &fx("dev_root.bin"),
        "--image",
        &fx("a.elf"),
        "--caps",
        "18",
        &fx("a.dev"),
    ];
    let b_elf = fx("b.elf");
    let (c, v) = json(&base);
    assert_eq!(c, 0, "{v}");
    assert_eq!(v["results"][0]["proof"], "native");
    assert_eq!(v["release"], false, "a development root is never a release");
    // The siblings of slot 1 under the v1 magic: a capsule leaf has its slot
    // in it now, so the old slot-free leaf folds to nothing, even with
    // --allow-dev.
    let d = std::env::temp_dir().join("nonos-proof-verify-v1-capsule");
    std::fs::create_dir_all(&d).unwrap();
    let mut v1 = std::fs::read(fx("b.dev")).unwrap();
    v1[..8].copy_from_slice(b"NZKPATH1");
    let lifted = d.join("b.v1");
    std::fs::write(&lifted, v1).unwrap();
    let mut allowed = base.to_vec();
    allowed[4] = &b_elf;
    allowed[6] = "59";
    allowed[7] = lifted.to_str().unwrap();
    allowed.push("--allow-dev");
    let (c, v) = json(&allowed);
    assert_eq!(c, 1, "{v}");
    assert_eq!(v["release"], false);
}
