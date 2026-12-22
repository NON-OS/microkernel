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

//! OP_STORE_PERSIST of a path inside a read-only tree is EACCES and leaves
//! the disk as it was, even for a file its caller made there: the boot load
//! would bring it back on every boot. /capsules is written by the installer
//! through OP_STORE_INSTALL; this handler is never its way to the disk.

use nonos_libc::set_keeping;

use super::fixture::{image, install, Layout};
use super::run::load;
use super::tests_tool_persist::persist;
use crate::files_fixture::{put, PID};
use crate::protocol::EACCES;
use crate::store::Store;

#[test]
fn a_file_in_a_read_only_tree_never_reaches_the_disk() {
    set_keeping(true);
    install(&image(&[], Layout::Installer));
    let mut s = Store::new();
    for dir in ["/etc", "/etc/nonos-recon", "/capsules", "/docs"] {
        s.mkdir(dir, PID).expect("mkdir");
    }
    let inside = ["/etc/nonos-recon/allowed_signers", "/capsules/x.elf"];
    for path in inside {
        put(&mut s, path, b"planted");
    }
    for path in inside.iter().copied().chain(["/etc//nonos-recon/./allowed_signers"]) {
        assert_eq!(persist(&mut s, path), EACCES, "{path}");
    }
    assert_eq!(load().map(|f| f.len()), Ok(0), "the disk as it was");
    put(&mut s, "/etc/nonos-reconx", b"beside the tree");
    assert_eq!(persist(&mut s, "/etc/nonos-reconx"), 0, "a name that only begins so");
    let names = load().map(|f| f.into_iter().map(|(n, _)| n).collect::<Vec<_>>());
    assert_eq!(names, Ok(vec![String::from("/etc/nonos-reconx")]));
    set_keeping(false);
}
