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

//! A program refused a window for holding its share of the scene, told on
//! screen: a one-way notice to the desktop shell (NDSH v1 OP_NOTIFY, as any
//! program sends one), shown as a warning toast under the compositor's name.
//! The program's name comes from the kernel's process table, last in the
//! line so that a toast that cuts it cuts only the name.

use alloc::vec;
use alloc::vec::Vec;
use core::mem::size_of;

use nonos_libc::slice::bytes::proc_stat_into;
use nonos_libc::{ipc_send, slice::service::service_lookup_into, ProcStatEntry, ProcStatHeader};

use crate::state::scene::MAX_LAYERS_PER_OWNER;

const SHELL: &[u8] = b"desktop_shell";
const NDSH_MAGIC: u32 = 0x4E44_5348;
const NDSH_VERSION: u16 = 1;
const OP_NOTIFY: u16 = 0x0005;
const LEVEL_WARN: u32 = 1;
const NOTIFY_BODY_MAX: usize = 128;
/// The most processes read to find a name.
const MAX_ENTRIES: usize = 256;

/// The words said: "16 windows at most for <name>". Under the shell's
/// "compositor: " a toast holds a name of up to 14 letters whole.
pub fn words(name: &[u8]) -> Vec<u8> {
    let mut out = alloc::format!("{MAX_LAYERS_PER_OWNER} windows at most for ").into_bytes();
    out.extend_from_slice(if name.is_empty() { b"one program" } else { name });
    out.truncate(NOTIFY_BODY_MAX);
    out
}

/// Tell the person `pid` was refused a window; false when the shell was
/// not reached (it is not up, or its inbox is full).
pub fn say(pid: u32) -> bool {
    let (mut port, mut owner) = (0u32, 0u32);
    if service_lookup_into(SHELL, Some(&mut port), Some(&mut owner)) < 0 || port == 0 {
        return false;
    }
    let text = words(&name_of(pid));
    let mut f = vec![0u8; 20 + 8 + NOTIFY_BODY_MAX];
    f[0..4].copy_from_slice(&NDSH_MAGIC.to_le_bytes());
    f[4..6].copy_from_slice(&NDSH_VERSION.to_le_bytes());
    f[6..8].copy_from_slice(&OP_NOTIFY.to_le_bytes());
    f[16..20].copy_from_slice(&((8 + NOTIFY_BODY_MAX) as u32).to_le_bytes());
    f[20..24].copy_from_slice(&LEVEL_WARN.to_le_bytes());
    f[24..28].copy_from_slice(&(text.len() as u32).to_le_bytes());
    f[28..28 + text.len()].copy_from_slice(&text);
    ipc_send(port as u64, &f) >= 0
}

/// The name the kernel's process table gives `pid`, or none.
fn name_of(pid: u32) -> Vec<u8> {
    let count = proc_stat_into(&mut []);
    if count <= 0 {
        return Vec::new();
    }
    let max = (count as usize).saturating_add(8).min(MAX_ENTRIES);
    let mut buf = vec![0u8; size_of::<ProcStatHeader>() + max * size_of::<ProcStatEntry>()];
    let got = (proc_stat_into(&mut buf[..]).max(0) as usize).min(max);
    (0..got)
        .map(|i| {
            let at = size_of::<ProcStatHeader>() + i * size_of::<ProcStatEntry>();
            // SAFETY: entry `i < got <= max` lies in the buffer, sized for
            // the header and `max` entries; read unaligned, as it is bytes.
            unsafe { core::ptr::read_unaligned(buf[at..].as_ptr() as *const ProcStatEntry) }
        })
        .find(|e| e.pid == pid)
        .map(|e| e.name[..(e.name_len as usize).min(e.name.len())].to_vec())
        .unwrap_or_default()
}
