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

//! Any run of setxattr, getxattr, removexattr and listxattr on a few paths,
//! with files forgotten and renamed between, through the attribute table of
//! the personality as it ships (`file/xattrs/xattr_table`), checked after
//! every step against a plain list: a name is taken only from a namespace
//! tmpfs keeps, XATTR_CREATE and XATTR_REPLACE answer as setxattr does, no
//! value past 64 KiB is kept, and a rename carries the attributes of a file,
//! and of everything under a directory, over those of the name it replaces.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

// The errno numbers the table answers with, at the path it names them by.
#[path = "../../../capsule_linux/src/linux"]
mod linux {
    pub mod abi {
        pub mod errno;
        mod errno_io;
        mod errno_sock;
    }
}
#[path = "../../../capsule_linux/src/linux/file/xattrs/xattr_table/mod.rs"]
mod xattr_table;

#[path = "xattr_table_rename.rs"]
mod rename;

// A directory, a file under it, a sibling whose name begins the same.
const PATHS: [&[u8]; 5] = [b"/home/a", b"/home/b", b"/tmp/c", b"/home/a/f", b"/home/ab"];
const NAMES: [&[u8]; 6] = [b"user.x", b"user.y", b"trusted.t", b"security.s", b"user.", b"other.z"];

use rename::Model;

fn named(n: &[u8]) -> bool {
    let known = ["user.", "trusted.", "security."]
        .iter()
        .any(|ns| n.len() > ns.len() && n.starts_with(ns.as_bytes()));
    !n.is_empty() && n.len() <= 255 && known
}

fuzz_target!(|data: &[u8]| {
    // The table is one static: forget every name a run can leave, the paths
    // and what a rename carries under them, before this run starts.
    for p in PATHS {
        for under in ["", "/f", "/f/f"] {
            xattr_table::forget(&[p, under.as_bytes()].concat());
        }
    }
    let mut m: Model = Vec::new();
    for op in data.chunks(4) {
        let [kind, a, b, c] = [0, 1, 2, 3].map(|i| op.get(i).copied().unwrap_or(0));
        let (path, name) = (PATHS[usize::from(a) % 5], NAMES[usize::from(b) % 6]);
        assert_eq!(xattr_table::check_name(name).is_ok(), named(name), "{name:?}");
        let at = m.iter().position(|(p, n, _)| p == path && n == name);
        match kind % 6 {
            0 => {
                // None, XATTR_CREATE, XATTR_REPLACE, both, or a bit setxattr
                // does not have.
                let flags = [0, 1, 2, 3, 4, 8][usize::from(c % 6)];
                let value = vec![c; usize::from(a) * 300];
                let got = xattr_table::set(path, name, value.clone(), flags);
                let want = match (flags, at) {
                    (f, _) if f > 2 => Err(22), // both flags, or another bit
                    (_, _) if value.len() > 65536 => Err(7),
                    (1, Some(_)) => Err(17),
                    (2, None) => Err(61),
                    (_, Some(i)) => Ok(m[i].2 = value),
                    (_, None) => Ok(m.push((path.to_vec(), name.to_vec(), value))),
                };
                assert_eq!(got, want, "setxattr {flags}");
            }
            1 => {
                let want = at.map(|i| m[i].2.clone()).ok_or(61);
                assert_eq!(xattr_table::get(path, name), want, "getxattr");
            }
            2 => {
                let want = at.map(|i| drop(m.remove(i))).ok_or(61);
                assert_eq!(xattr_table::remove(path, name), want, "removexattr");
            }
            3 => {
                xattr_table::forget(path);
                m.retain(|(p, _, _)| p != path);
            }
            4 => {
                let to = PATHS[usize::from(c) % 5];
                if !rename::allowed(&m, path, to) {
                    continue;
                }
                xattr_table::renamed(path, to);
                rename::moved(&mut m, path, to);
            }
            _ => {}
        }
        for p in PATHS {
            let want: Vec<u8> = m
                .iter()
                .filter(|e| e.0 == p)
                .flat_map(|e| e.1.iter().copied().chain([0]))
                .collect();
            assert_eq!(xattr_table::list(p), want, "listxattr {p:?}");
        }
    }
});
