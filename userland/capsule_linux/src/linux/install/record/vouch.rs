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

//! Vouching for a program the machine just installed.

use alloc::vec::Vec;

use nonos_libc::{mk_local_sign, mk_local_sign_len};
use nonos_linux_policy::vouch::in_a_domain;

use crate::linux::file::{key, store_write};

use crate::linux::attest_paths::beside;

/// The capabilities a guest is spawned with, which is none.
const GUEST_CAPS: u64 = 0;

/// Mint a trailer for `image` and write it beside `path`.
pub fn vouch(path: &[u8], image: &[u8]) -> bool {
    sign_beside(path, image, b".zk_trailer.bin")
}

/// Mint a trailer for `image`, a program, and write it beside `path` under
/// `suffix`.
pub(in crate::linux::install) fn sign_beside(path: &[u8], image: &[u8], suffix: &[u8]) -> bool {
    keep_beside(path, mint(image), suffix)
}

/// Mint a trailer for `bytes` under `domain` (a policy or its arguments',
/// nonos_linux_policy::vouch) and write it beside `path` under `suffix`.
pub(in crate::linux::install) fn sign_beside_in(
    domain: &[u8],
    path: &[u8],
    bytes: &[u8],
    suffix: &[u8],
) -> bool {
    let signed = in_a_domain(domain).then(|| sign(&[domain, bytes].concat())).flatten();
    keep_beside(path, signed, suffix)
}

fn keep_beside(path: &[u8], trailer: Option<Vec<u8>>, suffix: &[u8]) -> bool {
    let Some(trailer) = trailer else { return false };
    let at = beside(path, suffix);
    store_write(&key(&at), &trailer).is_ok()
}

/// The trailer this machine mints for `bytes`; None with no enrolled
/// identity, in a capsule that may not mint, or for bytes that begin with a
/// signing domain: only `sign_beside_in` signs those, so no downloaded file,
/// index or program is ever vouched for as a policy.
pub(in crate::linux::install) fn mint(bytes: &[u8]) -> Option<Vec<u8>> {
    if in_a_domain(bytes) {
        return None;
    }
    sign(bytes)
}

fn sign(bytes: &[u8]) -> Option<Vec<u8>> {
    let len = usize::try_from(mk_local_sign_len(bytes, GUEST_CAPS)).ok()?;
    let mut trailer: Vec<u8> = alloc::vec![0u8; len];
    let got = usize::try_from(mk_local_sign(bytes, GUEST_CAPS, &mut trailer)).ok()?;
    trailer.truncate(got);
    Some(trailer)
}

/// Every ELF a package lands, shared objects too: an interpreter loads them,
/// and the gate measures whatever it loads. Only reached with a `Verified`
/// package, so the machine only agrees to run authenticated bytes.
pub(in crate::linux::install) fn vouch_elf(at: &[u8], body: &[u8]) {
    if body.starts_with(b"\x7fELF") && !vouch(at, body) {
        let line = b"[LINUX] installed but unvouched: no enrolled root, or may not mint\n";
        let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
    }
}
