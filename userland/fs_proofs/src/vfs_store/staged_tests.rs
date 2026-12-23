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

//! The boot load (store/fdtable/packages.rs) leaves on disk a record that
//! stands in a read-only tree no record is written to: a file planted under
//! /etc/nonos-recon before the handlers refused it would otherwise be the
//! trust root of recon probe at every boot. /capsules and /pkg load from disk.

use crate::blk::store::StoreEntry;
use crate::server::generation::current;
use crate::store::Store;

fn entry(name: &str) -> StoreEntry {
    StoreEntry { name: String::from(name), data: b"key".to_vec(), streamed: None }
}

#[test]
fn a_record_in_a_read_only_tree_never_loaded_is_left_on_disk() {
    let never = [
        "/etc/nonos-recon/allowed_signers",
        "/etc/nonos-recon/more/allowed_signers",
        "/etc/nonos-recon",
        "/toolchains/rust/bin/rustc",
    ];
    let kept = ["/capsules/x.elf", "/pkg/x", "/etc/hosts", "/etc/nonos-reconx", "/docs/k"];
    let mut s = Store::new();
    let seen = current();
    s.adopt_staged(never.iter().chain(&kept).map(|n| entry(n)).collect());
    assert!(current() > seen, "the desktop learns the store moved");
    for name in never {
        assert!(!s.exists(name), "{name}");
    }
    for name in kept {
        assert!(s.exists(name), "{name}");
    }
}
