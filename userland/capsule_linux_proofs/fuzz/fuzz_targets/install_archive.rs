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
//! Any bytes as a package the installer unpacks: raw tar, gzip, zstd or xz
//! around a tar, or a Debian ar of a control and a data member. Nothing may
//! panic or run on. Every member's bytes lie inside the tar they came from,
//! together no more than it, unpacking stays within MAX_INFLATED, and every
//! name the installer accepts is relative and has no `..` component.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_capsule_linux_proofs::install::deb::ar::members;
use nonos_capsule_linux_proofs::install::member::name::member_refused;
use nonos_capsule_linux_proofs::install::tar::walk;
use nonos_capsule_linux_proofs::install::unpacked::{unpacked, MAX_INFLATED};

/// The members of one tar, held to the bounds the installer relies on.
fn check_tar(tar: &[u8]) {
    let (lo, hi) = (tar.as_ptr() as usize, tar.as_ptr() as usize + tar.len());
    let w = walk(tar);
    let mut held = 0usize;
    for e in &w.entries {
        let at = e.body.as_ptr() as usize;
        assert!(
            e.body.is_empty() || (at >= lo && at + e.body.len() <= hi),
            "a body outside its tar"
        );
        held += e.body.len();
        if member_refused(&e.name).is_none() {
            assert_ne!(e.name.first(), Some(&b'/'), "an absolute name accepted");
            assert!(!e.name.split(|b| *b == b'/').any(|p| p == b".."), "a `..` name accepted");
        }
    }
    assert!(held <= tar.len(), "members hold more than their tar");
}

/// A compressed or bare tar as the installer opens it.
fn check_packed(bytes: &[u8]) {
    if let Some(tar) = unpacked(bytes) {
        assert!(tar.len() <= MAX_INFLATED);
        check_tar(&tar);
    }
}

fuzz_target!(|data: &[u8]| {
    check_tar(data);
    check_packed(data);
    if let Some(list) = members(data) {
        for (_, body) in list.iter().take(8) {
            check_packed(body);
        }
    }
});
