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

//! The one way the argv of a process is set: within `ARGV_BYTES_MAX` and
//! `ARGV_WORDS_MAX`, or not at all.
//! An argv past the bound is said on serial and refused, and the process keeps
//! an empty argv, so nothing runs on a cut one (`argv_bound`).

use alloc::string::String;
use alloc::vec::Vec;

use super::argv_bound::{fits, joined_len, ARGV_BYTES_MAX, ARGV_WORDS_MAX};

/// Sets `pid` argv to `words`, or refuses them: false when they pass the
/// bound or the pid is gone. On aarch64 a native start header gets the
/// kernel hwcap words first (cpu/start_words.rs), counted in the bound.
pub fn set_argv(pid: u32, words: Vec<String>) -> bool {
    #[cfg(target_arch = "aarch64")]
    let words = with_hwcaps(words);
    if !fits(&words) {
        let (n, w) = (joined_len(&words), words.len());
        crate::log_warn!(
            "[SPAWN] argv of {n} bytes, {w} words passes {ARGV_BYTES_MAX}, {ARGV_WORDS_MAX}: refused"
        );
        return false;
    }
    crate::process::with_process(pid, |pcb| *pcb.argv.lock() = words).is_some()
}

#[cfg(target_arch = "aarch64")]
fn with_hwcaps(mut words: Vec<String>) -> Vec<String> {
    use crate::arch::aarch64::cpu::{hwcap, hwcap_read, start_words};
    let offered = crate::arch::aarch64::fpu::sme_switch::offered();
    start_words::put(&mut words, hwcap::hwcaps(&hwcap_read::read(), offered));
    words
}
