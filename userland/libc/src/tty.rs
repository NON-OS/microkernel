// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Whether a standard stream reaches a terminal, and its size. A launcher
//! that renders the output of a child says which of the streams of the child reach
//! its screen; the child asks before choosing colour and columns.

use crate::syscall::{call_raw, N_MK_TTY_QUERY, N_MK_TTY_SET};

/// Standard streams, as bits of `mk_tty_set` `streams`.
pub const TTY_STDIN: u64 = 1 << 0;
pub const TTY_STDOUT: u64 = 1 << 1;
pub const TTY_STDERR: u64 = 1 << 2;

/// Say which of child `pid` streams reach the terminal of the caller, and its
/// size in cells. The parent of Only the child may; zero streams clears it.
pub fn mk_tty_set(pid: u32, streams: u64, cols: u16, rows: u16) -> i64 {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    unsafe { call_raw(N_MK_TTY_SET, [pid as u64, streams, cols as u64, rows as u64, 0, 0]) }
}

/// The size, as `(cols, rows)`, of the terminal the stream of the caller `fd`
/// (0, 1 or 2) reaches, or `None` when it reaches none.
pub fn mk_tty_query(fd: u32) -> Option<(u16, u16)> {
    // SAFETY: any pointer passed is from the borrowed slices of this function or
    // references, live and as long as the length beside it for the call.
    let rc = unsafe { call_raw(N_MK_TTY_QUERY, [fd as u64, 0, 0, 0, 0, 0]) };
    (rc >= 0).then_some(((rc & 0xFFFF) as u16, ((rc >> 16) & 0xFFFF) as u16))
}

/*
 * A launcher whose screen takes a child stderr and not its stdout (`> f`)
 * still reads both from the one output channel. A child that writes both
 * there then starts each message with the stream it came from, so the
 * launcher keeps stderr on its screen and stdout for the file.
 */
/// First byte of a message from stdout, on a split channel.
pub const TAG_STDOUT: u8 = 1;
/// First byte of a message from stderr, on a split channel.
pub const TAG_STDERR: u8 = 2;
/// First byte of the report of a boxed run to the terminal that started it, then
/// the 16-byte key that terminal gave it: a guest, never told the key, cannot
/// write one (capsule_linux boxed/frames.rs, capsule_terminal jobs/box_hold.rs).
pub const TAG_BOX: u8 = 3;
