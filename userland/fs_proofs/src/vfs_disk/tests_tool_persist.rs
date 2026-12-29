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

//! A tool run lives one boot (ADR 0006, the run page): OP_STORE_PERSIST of
//! a path inside a tool tree is EACCES, on a boot that keeps files too, and
//! leaves the disk as it was, so no new run reaches the disk.
//! The same persist of a file outside the trees reaches the disk.

use nonos_libc::set_keeping;

use super::fixture::{image, install, Layout};
use super::run::load;
use crate::files_fixture::{put, PID};
use crate::protocol::{decode_request, EACCES, HDR_LEN, OP_STORE_PERSIST};
use crate::store::Store;
use crate::vfs_handlers::store_persist::store_persist;

/// The status of OP_STORE_PERSIST of `path` from its owner.
pub(super) fn persist(s: &mut Store, path: &str) -> i32 {
    let payload = [&PID.to_le_bytes()[..], &[path.len() as u8], path.as_bytes()].concat();
    let len = (payload.len() as u32).to_le_bytes();
    let head = [&0x4E4F_5646u32.to_le_bytes()[..], &[1, 0], &OP_STORE_PERSIST.to_le_bytes()];
    let b = [&head.concat()[..], &[0; 8], &len, &payload].concat();
    let rx = store_persist(s, decode_request(&b).expect("a well formed frame"), PID);
    i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status word"))
}

#[test]
fn a_file_of_a_tool_run_never_reaches_the_disk() {
    set_keeping(true);
    install(&image(&[], Layout::Installer));
    let mut s = Store::new();
    for dir in ["/tmp", "/tmp/cc", "/tmp/cc/00000000000000aa.1", "/tmp/rustc", "/tmp/go", "/docs"] {
        s.mkdir(dir, PID).expect("mkdir");
    }
    let inside = ["/tmp/cc/00000000000000aa.1/out", "/tmp/rustc/x", "/tmp/go/x", "/tmp/cc/x"];
    for path in inside {
        put(&mut s, path, b"one boot only");
    }
    for path in inside.iter().copied().chain(["/tmp/cc/./x", "/tmp//go/x"]) {
        assert_eq!(persist(&mut s, path), EACCES, "{path}");
    }
    assert_eq!(load().map(|f| f.len()), Ok(0), "the disk as it was");
    put(&mut s, "/docs/kept", b"kept");
    put(&mut s, "/tmp/ccx", b"beside the tree");
    assert_eq!(persist(&mut s, "/docs/kept"), 0);
    assert_eq!(persist(&mut s, "/tmp/ccx"), 0, "a name that only begins so");
    let names = load().map(|f| f.into_iter().map(|(n, _)| n).collect::<Vec<_>>());
    assert_eq!(names, Ok(vec![String::from("/docs/kept"), String::from("/tmp/ccx")]));
    set_keeping(false);
}

#[test]
fn a_persist_under_usr_or_bin_is_refused_as_under_capsules() {
    set_keeping(true);
    install(&image(&[], Layout::Installer));
    let mut s = Store::new();
    let files = ["/capsules/x.elf", "/usr/lib/x.py", "/bin/x"];
    for dir in ["/capsules", "/usr", "/usr/lib", "/bin"] {
        s.mkdir(dir, 0).expect("vfs seeds the tree");
    }
    for path in files {
        put(&mut s, path, b"laid by the image");
        assert_eq!(persist(&mut s, path), EACCES, "{path}");
    }
    assert_eq!(load().map(|f| f.len()), Ok(0), "the disk as it was");
    set_keeping(false);
}
