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

// The root a process starts in when its start header (args/nonos.rs) names
// no "cwd=": every cwd= word is applied by args/nonos.rs, in order, as
// before, and any one of them means no root is asked for. With none, a
// process that holds IPC asks MkFileRoot (abi/syscalls.toml desc.MFRT) of
// its own pid and starts in the root it answers, the root the file service
// holds it to. A process without IPC never asks, since the call needs IPC.
// No root, any error, or an answer that is not an absolute path within the
// buffer leaves none, so the start is in "/" as before.

use crate::vec::Vec;

/// The longest root taken, the start buffer of the C library less its NUL
/// (crt1.c __nonos_start_cwd), so both libraries start the same process in
/// the same directory.
const ROOT_MAX: usize = 255;

/// `holds_ipc` is MkCapCheck of IPC for this process; `file_root` is
/// MkFileRoot of this process into the buffer, its answer as the kernel
/// gives it.
pub fn start_dir(
    header: &[Vec<u8>],
    holds_ipc: impl FnOnce() -> bool,
    file_root: impl FnOnce(&mut [u8]) -> i64,
) -> Option<Vec<u8>> {
    if header.iter().any(|w| w.starts_with(b"cwd=")) || !holds_ipc() {
        return None;
    }
    let mut root = Vec::new();
    root.resize(ROOT_MAX, 0u8);
    let n = usize::try_from(file_root(&mut root)).ok()?;
    if n > root.len() {
        return None;
    }
    root.truncate(n);
    if root.first() != Some(&b'/') {
        return None;
    }
    Some(root)
}
