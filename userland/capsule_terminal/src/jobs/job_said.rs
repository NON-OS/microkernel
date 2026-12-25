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

//! The lines job control says, in plain words: what Ctrl+Z did, what `fg`,
//! `bg` and `jobs` answer, and the one notice a job that ends behind the
//! prompt leaves. A job is named by its number in brackets and the line it
//! was run as, so `fg 1` reads off the line above it.

use alloc::format;
use alloc::vec::Vec;

/// Ctrl+Z paused job `id`.
pub fn paused(id: u32, cmd: &[u8]) -> Vec<u8> {
    let cmd = core::str::from_utf8(cmd).unwrap_or("this job");
    format!("[{id}] Paused: {cmd}. Type fg {id} to bring it back, or bg {id} to let it run behind.")
        .into_bytes()
}

/// Ctrl+Z on a job that cannot pause, and why.
pub fn not_paused(cmd: &[u8], why: &str) -> Vec<u8> {
    let cmd = core::str::from_utf8(cmd).unwrap_or("this job");
    format!("Ctrl+Z: {cmd} can't be paused: {why}. Ctrl+C stops it.").into_bytes()
}

/// `fg` brought job `id` to the front.
pub fn in_front(id: u32, cmd: &[u8]) -> Vec<u8> {
    [format!("[{id}] ").as_bytes(), cmd].concat()
}

/// `bg` let job `id` run on behind the prompt.
pub fn behind(id: u32, cmd: &[u8]) -> Vec<u8> {
    let cmd = core::str::from_utf8(cmd).unwrap_or("this job");
    format!("[{id}] {cmd} runs on behind the prompt.").into_bytes()
}

/// `bg` on a job already running behind.
pub fn already_behind(id: u32) -> Vec<u8> {
    format!("bg: job {id} is already running behind the prompt.").into_bytes()
}

/// A job that ended behind the prompt, said once, as it is taken away.
pub fn ended(id: u32, cmd: &[u8], status: i32) -> Vec<u8> {
    let cmd = core::str::from_utf8(cmd).unwrap_or("");
    match status {
        0 => format!("[{id}] Done {cmd}"),
        s => format!("[{id}] Ended with status {s}: {cmd}"),
    }
    .into_bytes()
}

/// A row of `jobs`: running, paused, or done and not yet taken away.
pub fn row(id: u32, state: &str, cmd: &[u8]) -> Vec<u8> {
    [format!("[{id}] {state} ").as_bytes(), cmd].concat()
}

/// What `fg` or `bg` says when there is no job for it.
pub fn none_to(verb: &str) -> Vec<u8> {
    format!("{verb}: there is no job to bring back. jobs lists them.").into_bytes()
}

/// A job number that names no job.
pub fn no_such(verb: &str, id: u32) -> Vec<u8> {
    format!("{verb}: there is no job {id}. jobs lists them.").into_bytes()
}

/// A word that is not a job number.
pub fn not_a_number(verb: &str) -> Vec<u8> {
    format!("{verb}: a job is named by its number, as jobs lists it: {verb} 1").into_bytes()
}

/// A paused program that would not go on.
pub fn would_not_go_on(verb: &str, id: u32) -> Vec<u8> {
    format!("{verb}: job {id} would not go on, so it stays paused.").into_bytes()
}
