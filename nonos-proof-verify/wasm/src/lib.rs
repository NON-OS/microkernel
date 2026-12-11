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

//! `nonos-proof-verify` for a browser tab. The page hands the module its
//! files by name, then runs the command line on them, and reads back what
//! the command would print and exit with:
//!
//! ```text
//!     npv_alloc(len) -> ptr                 a buffer the page fills
//!     npv_free(ptr, len)                    give it back
//!     npv_reset()                           forget every file and output
//!     npv_file(name, name_len, data, len) -> 0, or 100 for a name not UTF-8
//!                                           or a null buffer
//!     npv_run(args, args_len) -> exit code  the arguments, NUL-separated,
//!                                           without the program name:
//!                                           0 verified, 1 failed, 2 could
//!                                           not check
//!     npv_stdout(buf, len) -> full len      the report, as the command
//!     npv_stderr(buf, len) -> full len      prints it (--json for v1 JSON)
//! ```
//!
//! A file the arguments name and the page did not hand over cannot be read,
//! exactly as a missing file on disk: the run says could-not-check.

mod buffers;
mod output;
#[cfg(test)]
mod tests;

use buffers::bytes;
pub use buffers::{npv_alloc, npv_free};
pub use output::{npv_stderr, npv_stdout};
use std::collections::BTreeMap;
use std::sync::Mutex;

use nonos_proof_verify::cli;

const BAD: u32 = 100;

struct State {
    files: BTreeMap<String, Vec<u8>>,
    stdout: String,
    stderr: String,
}

static STATE: Mutex<State> =
    Mutex::new(State { files: BTreeMap::new(), stdout: String::new(), stderr: String::new() });

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|p| p.into_inner())
}

/// Clear the files and output from the previous invocation.
#[no_mangle]
pub extern "C" fn npv_reset() {
    let mut s = state();
    s.files.clear();
    s.stdout.clear();
    s.stderr.clear();
}

/// # Safety
/// `name` points to `name_len` readable bytes and `data` to `len` (either
/// may be null with a length of 0). Both are copied.
#[no_mangle]
pub unsafe extern "C" fn npv_file(
    name: *const u8,
    name_len: usize,
    data: *const u8,
    len: usize,
) -> u32 {
    // SAFETY: the caller supplies readable byte ranges for the call.
    let (Some(n), Some(d)) = (unsafe { bytes(name, name_len) }, unsafe { bytes(data, len) }) else {
        return BAD;
    };
    let Ok(n) = core::str::from_utf8(n) else {
        return BAD;
    };
    state().files.insert(n.to_string(), d.to_vec());
    0
}

/// The command line over the files handed in so far.
pub fn run(args: &[String]) -> i32 {
    let files = std::mem::take(&mut state().files);
    let read = |name: &str| -> Result<Vec<u8>, String> {
        files.get(name).cloned().ok_or_else(|| nonos_proof_verify::missing_file(name))
    };
    let out = cli(args, &read);
    let mut s = state();
    s.files = files;
    s.stdout = out.stdout;
    s.stderr = out.stderr;
    out.code
}

/// # Safety
/// `args` points to `len` readable bytes, or is null with `len` 0.
#[no_mangle]
pub unsafe extern "C" fn npv_run(args: *const u8, len: usize) -> i32 {
    // SAFETY: the caller supplies readable byte ranges for the call.
    let Some(b) = (unsafe { bytes(args, len) }) else {
        return 2;
    };
    let Ok(text) = core::str::from_utf8(b) else {
        return 2;
    };
    let args: Vec<String> =
        if text.is_empty() { Vec::new() } else { text.split('\0').map(String::from).collect() };
    run(&args)
}
