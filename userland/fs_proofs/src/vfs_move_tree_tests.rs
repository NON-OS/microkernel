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

//! A tree moved onto a directory that encloses a read-only tree names its
//! entries inside that tree: /a holding nonos-recon/allowed_signers, renamed
//! to /etc, would stand at /etc/nonos-recon/allowed_signers. The rename
//! handler refuses it with the errno of every other read-only refusal, and
//! the store is left as it was.

use crate::files_fixture::{put, PID};
use crate::protocol::{Request, EACCES, HDR_LEN, OP_RENAME};
use crate::server::{path, util};
use crate::store::Store;

#[path = "../../capsule_vfs/src/server/handlers/rename.rs"]
mod rename;

const PLANT: &str = "/a/nonos-recon/allowed_signers";
const LANDS: &str = "/etc/nonos-recon/allowed_signers";

/// A store holding /a/nonos-recon/allowed_signers, and /etc empty when `etc`.
fn planted(etc: bool) -> Store {
    let mut s = Store::new();
    for dir in ["/a", "/a/nonos-recon"] {
        s.mkdir(dir, PID).expect("mkdir");
    }
    put(&mut s, PLANT, b"key");
    if etc {
        s.mkdir("/etc", PID).expect("mkdir /etc");
    }
    s
}

fn send(s: &mut Store, a: &str, b: &str, tail: &[u8]) -> i32 {
    let pid = PID.to_le_bytes();
    let parts = [&pid[..], &[a.len() as u8], a.as_bytes(), &[b.len() as u8], b.as_bytes(), tail];
    let payload = parts.concat();
    let req = Request { op: OP_RENAME, flags: 0, request_id: 1, payload: &payload };
    let rx = rename::rename(s, req, PID);
    i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status word"))
}

#[test]
fn rename_of_a_tree_onto_a_directory_enclosing_a_read_only_tree_is_refused() {
    // An empty /etc would be replaced by the moved tree, as rename(2) replaces it.
    let cases: [(&str, &[u8], bool); 4] =
        [("/etc", &[], false), ("/etc", &[], true), ("/etc", &[1], true), ("/", &[], false)];
    for (new, tail, etc) in cases {
        let mut s = planted(etc);
        assert_eq!(send(&mut s, "/a", new, tail), EACCES, "{new} {tail:?} {etc}");
        assert!(s.exists(PLANT) && !s.exists(LANDS), "{new} {tail:?} {etc}");
    }
    let mut s = planted(false);
    assert_eq!(send(&mut s, "/a", "/b", &[]), 0, "a tree moves elsewhere");
    assert!(s.exists("/b/nonos-recon/allowed_signers") && !s.exists(PLANT));
}
