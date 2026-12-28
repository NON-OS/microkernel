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

//! A run whose program did not read for want of memory says so where the
//! person looks: in a notice on the desktop for a run in its own window, on
//! the terminal for a terminal run, and on the log for both.

use nonos_app_skeleton::discover::lookup_service;
use nonos_libc::ipc_send;

use super::run_mode::Mode;
use super::run_room::{short, words, NOTICE_MAX};

// Hand-synced with capsule_desktop_shell protocol::{MAGIC, OP_NOTIFY}.
const NDSH: u32 = 0x4E44_5348;
const NDSH_VERSION: u16 = 1;
const OP_NOTIFY: u16 = 0x0005;
const HDR: usize = 20;
const LEVEL_WARN: u32 = 1;

/// Said when `program` bytes of `name` did not read in this run's heap and
/// the heap is the reason; whether it was said.
pub(super) fn said(name: &str, program: u64, mode: Mode) -> bool {
    let (heap, large) = super::heap::taken();
    let Some(s) = short(program, heap as u64, large, super::file::free_kb()) else {
        return false;
    };
    let line = words(name, s);
    super::say::say(alloc::format!("[LINUX] {line}\n").as_bytes());
    match mode {
        Mode::Cli => super::console::say(alloc::format!("linux: {line}\n").as_bytes()),
        Mode::Window => notice(line.as_bytes()),
    }
    true
}

/// A warning notice on the desktop; a shell that is not there shows none.
fn notice(text: &[u8]) {
    let Some(shell) = lookup_service(b"desktop_shell") else { return };
    let text = &text[..text.len().min(NOTICE_MAX)];
    let mut frame = [0u8; HDR + 8 + NOTICE_MAX];
    frame[0..4].copy_from_slice(&NDSH.to_le_bytes());
    frame[4..6].copy_from_slice(&NDSH_VERSION.to_le_bytes());
    frame[6..8].copy_from_slice(&OP_NOTIFY.to_le_bytes());
    frame[16..20].copy_from_slice(&((8 + NOTICE_MAX) as u32).to_le_bytes());
    frame[20..24].copy_from_slice(&LEVEL_WARN.to_le_bytes());
    frame[24..28].copy_from_slice(&(text.len() as u32).to_le_bytes());
    frame[28..28 + text.len()].copy_from_slice(text);
    let _ = ipc_send(u64::from(shell.port), &frame);
}
