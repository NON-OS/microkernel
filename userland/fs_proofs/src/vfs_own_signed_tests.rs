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

//! The signed files of a chain start (ADR 0024, the clients page): a run
//! of a tree with bundle B stats and opens for read the certificate,
//! manifest and trailer of each row whose tree has bundle B, and no other
//! name of `/capsules`, no row of another bundle, no list, no write.

use super::{open, own, pair, TABLE};
use crate::protocol::{OP_LIST, OP_OPEN, OP_STAT, OP_UNLINK, O_WRITE};

#[test]
fn the_signed_files_of_a_row_of_the_own_bundle_alone() {
    for row in ["cargo", "rustc"] {
        for end in [".nonos_id_cert.bin", ".manifest.bin", ".zk_trailer.bin"] {
            let path = format!("/capsules/tc-{row}{end}");
            assert!(own(OP_STAT, &pair(&path), TABLE) && own(OP_OPEN, &open(&path, 0), TABLE));
            assert!(!own(OP_OPEN, &open(&path, O_WRITE), TABLE), "{path}");
            assert!(!own(OP_LIST, &pair(&path), TABLE) && !own(OP_UNLINK, &pair(&path), TABLE));
        }
    }
    let refused = [
        "/capsules/tc-clang.manifest.bin",
        "/capsules/tc-cc.manifest.bin",
        "/capsules/tc-cargo.other.bin",
        "/capsules/tc-cargo.manifest.binx",
        "/capsules/tc-.manifest.bin",
        "/capsules/cargo.manifest.bin",
        "/capsules/x/tc-cargo.manifest.bin",
        "/capsules",
    ];
    for path in refused {
        assert!(
            !own(OP_STAT, &pair(path), TABLE) && !own(OP_OPEN, &open(path, 0), TABLE),
            "{path}"
        );
    }
    assert!(!own(OP_LIST, &pair("/capsules"), TABLE));
}
