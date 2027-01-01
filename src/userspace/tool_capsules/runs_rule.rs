// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What holds the one slot of a tool, and for how long (NKA-2026-139). Each tool
//! has one name and one endpoint, so a live instance refuses every other run
//! of it. A program holding FileSystem could start a tool that reads stdin
//! and never feed it: the tool waited for ever, the slot stayed taken, and
//! the person run of it in the terminal was refused.
//!
//! A run now ends with the program that started it, a stdin its parent has
//! never fed reads as ended once `UNFED_STDIN_MS` has passed, and a refused
//! run names the program that holds the slot. A run of the Terminal is that
//! of the person, and its stdin never ends by the clock: a program may work
//! for minutes before it asks, and a person may read for minutes before they
//! answer. The Terminal closes it when nothing is to be typed. Pure, so kernel_proofs holds it.

use alloc::vec::Vec;

/// How long the stdin of a tool may go unfed from its start before a read of it
/// is the end of input, unless the Terminal started it.
pub const UNFED_STDIN_MS: u64 = 60_000;

/// One live run of a tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    /// The service name of the tool.
    pub name: &'static str,
    /// The process of the tool.
    pub pid: u32,
    /// The program that ran it, which alone feeds its stdin.
    pub parent: u32,
    /// When it started, in the milliseconds of the kernel.
    pub started_ms: u64,
    /// Whether its parent is the Terminal.
    pub by_person: bool,
    /// Whether its parent has written to its stdin, a close included.
    pub fed: bool,
}

/// The runs that end with `parent`.
pub fn ended_with(runs: &[Run], parent: u32) -> Vec<u32> {
    runs.iter().filter(|r| r.parent == parent).map(|r| r.pid).collect()
}

/// Whether a read of `run` stdin, with nothing queued, is the end of input
/// at `now_ms`. A clock read before the start counts as no time passed.
pub fn stdin_ended(run: &Run, now_ms: u64) -> bool {
    !run.by_person && !run.fed && now_ms.saturating_sub(run.started_ms) >= UNFED_STDIN_MS
}

/// The live run that holds the slot of tool `name`, if one does.
pub fn holder<'a>(runs: &'a [Run], name: &[u8]) -> Option<&'a Run> {
    runs.iter().find(|r| r.name.as_bytes() == name)
}
