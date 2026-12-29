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

//! /usr and /bin as the image laid them: every write a session asks under
//! either tree is refused with the errno /capsules gives, a move or copy into
//! or out of either is refused, and the records a disk holds there still load.

use super::send;
use crate::files_fixture::{put, PID};
use crate::protocol::{
    Request, EACCES, HDR_LEN, OP_CHMOD, OP_COPY, OP_MKDIR, OP_RENAME, OP_TRUNCATE, OP_UNLINK,
};
use crate::server::{mkdir::mkdir, never_staged, path, util};
use crate::store::{CallerRoot::Unrooted, OpenMode, Store};

#[path = "../../capsule_vfs/src/server/handlers/chmod.rs"]
mod chmod;
#[path = "../../capsule_vfs/src/server/handlers/truncate.rs"]
mod truncate;
#[path = "../../capsule_vfs/src/server/handlers/unlink.rs"]
mod unlink;

const SYSTEM: [&str; 3] = ["/capsules/std_proof.elf", "/usr/lib/python3/os.py", "/bin/nsh"];

/// A store holding each file of SYSTEM, seeded as vfs seeds it, and /work/x.
fn seeded() -> Store {
    let mut s = Store::new();
    for dir in ["/capsules", "/usr", "/usr/lib", "/usr/lib/python3", "/bin", "/work"] {
        s.mkdir(dir, 0).expect("vfs seeds the tree");
    }
    for file in SYSTEM {
        put(&mut s, file, b"laid");
    }
    put(&mut s, "/work/x", b"mine");
    s
}

/// The status of `op` on `path` from PID, with `tail` after the path.
fn one(s: &mut Store, op: u16, path: &str, tail: &[u8]) -> i32 {
    let parts = [&PID.to_le_bytes()[..], &[path.len() as u8], path.as_bytes(), tail];
    let payload = parts.concat();
    let req = Request { op, flags: 0, request_id: 1, payload: &payload };
    let rx = match op {
        OP_CHMOD => chmod::chmod(s, req, PID),
        OP_TRUNCATE => truncate::truncate(s, req, PID),
        OP_MKDIR => mkdir(s, req, PID, || Unrooted),
        _ => unlink::unlink(s, req, PID),
    };
    i32::from_le_bytes(rx[HDR_LEN..HDR_LEN + 4].try_into().expect("a status word"))
}

#[test]
fn usr_and_bin_are_read_only_roots_and_their_neighbours_are_not() {
    for p in ["/usr", "/usr/lib/python3/os.py", "/bin", "/bin/nsh", "/usr//lib"] {
        let p = path::normalize(p).expect("a path");
        assert!(path::is_read_only(&p), "{p}");
    }
    for p in ["/usrx", "/binary", "/home/nonos/.local/lib/x", "/linux/usr/bin/x", "/work/usr"] {
        assert!(!path::is_read_only(p), "{p}");
    }
}

#[test]
fn records_a_disk_holds_under_usr_and_bin_still_load() {
    for name in ["/usr/lib/python3/os.py", "/bin/nsh", "/capsules/x.elf"] {
        assert!(!never_staged(name), "{name}");
    }
    assert!(never_staged("/etc/nonos-recon/allowed_signers"));
}

#[test]
fn a_session_write_under_usr_or_bin_gets_the_errno_of_capsules() {
    for file in SYSTEM {
        let mut s = seeded();
        assert_eq!(one(&mut s, OP_UNLINK, file, &[]), EACCES, "unlink {file}");
        assert_eq!(one(&mut s, OP_TRUNCATE, file, &0u64.to_le_bytes()), EACCES, "truncate {file}");
        assert_eq!(one(&mut s, OP_CHMOD, file, &0o777u16.to_le_bytes()), EACCES, "chmod {file}");
        assert!(s.exists(file), "{file}");
    }
    for dir in ["/usr/local", "/bin/new", "/usr/lib/python3/site-packages"] {
        let mut s = seeded();
        assert_eq!(one(&mut s, OP_MKDIR, dir, &[]), EACCES, "mkdir {dir}");
        assert!(!s.exists(dir), "{dir}");
    }
    let mut s = seeded();
    assert_eq!(one(&mut s, OP_UNLINK, "/work/x", &[]), 0, "a file of the session goes");
    assert_eq!(one(&mut s, OP_MKDIR, "/work/usr", &[]), 0, "a tree of the session grows");
}

#[test]
fn a_handle_opened_under_usr_or_bin_carries_no_write() {
    for file in SYSTEM {
        let mut s = seeded();
        let mode = OpenMode::new(false, false, false, false, !path::is_read_only(file));
        let fd = s.open(file, PID, mode).expect("open for reading");
        assert!(s.write(fd, PID, b"over").is_err(), "{file}");
        assert_eq!(s.read(fd, PID, 8).unwrap(), b"laid", "{file}");
    }
}

#[test]
fn a_move_or_copy_into_or_out_of_usr_or_bin_is_refused() {
    for file in SYSTEM {
        let mut s = seeded();
        assert_eq!(send(&mut s, OP_RENAME, "/work/x", file, &[]), EACCES, "over {file}");
        assert_eq!(send(&mut s, OP_RENAME, file, "/work/y", &[]), EACCES, "out of {file}");
        assert_eq!(send(&mut s, OP_COPY, "/work/x", file, &[]), EACCES, "copy over {file}");
        assert!(s.exists(file) && s.exists("/work/x") && !s.exists("/work/y"), "{file}");
    }
    for root in ["/usr", "/bin"] {
        let mut s = seeded();
        assert_eq!(send(&mut s, OP_RENAME, root, "/work/r", &[]), EACCES, "{root}");
        assert_eq!(send(&mut s, OP_RENAME, "/work", root, &[1]), EACCES, "{root}");
    }
}
