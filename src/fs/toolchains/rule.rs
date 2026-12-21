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

//! The ABI of `MkToolchainList` and who may call it, pure, so `kernel_proofs`
//! holds it.

/// One answer: the name field, the root, the body length.
pub(crate) const ENTRY_LEN: usize = 72;

/// The answer for a bundle, as the caller reads it: the name, zero padded to
/// 32 bytes as the bundle header holds it, the 32-byte root, the body length
/// little-endian.
pub(crate) fn entry(name: &str, root: &[u8; 32], body_len: u64) -> [u8; ENTRY_LEN] {
    let mut out = [0u8; ENTRY_LEN];
    let name = name.as_bytes();
    // A bundle Name is at most 32 bytes, so nothing is cut here.
    let n = name.len().min(32);
    out[..n].copy_from_slice(&name[..n]);
    out[32..64].copy_from_slice(root);
    out[64..].copy_from_slice(&body_len.to_le_bytes());
    out
}

/// Whether `caller` may read the bundles: the vfs capsule the kernel spawned
/// last and marked, still alive, or a system tier process that is one of
/// the disk installers of the kernel, as `MkTpmOwner` asks.
pub(crate) fn may_read(caller: u32, vfs: u32, alive: bool, system: bool, installer: bool) -> bool {
    caller != 0 && ((caller == vfs && alive) || (system && installer))
}

/// The vfs mark once `pid` is handed to a new process: cleared when it
/// named that pid, so a recycled pid never carries it.
pub(crate) fn mark_after(mark: u32, pid: u32) -> u32 {
    if mark == pid {
        0
    } else {
        mark
    }
}
