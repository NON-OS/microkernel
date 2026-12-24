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

//! How long an argv may be, as `MkArgs` hands it back: the words joined with
//! a NUL between each. Every place that sets the argv of a process holds to it
//! (`argv::set_argv`), and userland reads argv into a buffer of the same size
//! (`nonos_libc::ARGV_BYTES_MAX`, pinned equal by scripts/check_argv_bound.py).
//! The argv of an install carries its policy as 640 hex since I-C5, about 720 bytes;
//! read into 256 it came back empty and the install ran in the run heap. The
//! words are bounded too: the kernel keeps them as one `String` each for the
//! life of the process, and crt1 reads them into a fixed table of slots. Pure,
//! so the host proofs hold it.

use alloc::string::String;

/// The most bytes an argv may join to: a start header full to every bound of
/// `start_env.rs`, 17472 bytes, with room for the arguments beside it.
pub const ARGV_BYTES_MAX: usize = 32768;
/// The most words an argv may hold, the slots of crt1 less its terminator.
/// Each word is a `String` in a heap block of 64 bytes or more, so 1024
/// words and 32768 bytes hold at most about 168 KB per process, under the
/// 180 KB 4096 bytes allowed with no word bound (ADR 0004, environment).
pub const ARGV_WORDS_MAX: usize = 1024;

/// The bytes `MkArgs` would return for `words`.
pub fn joined_len(words: &[String]) -> usize {
    // An indexed loop: the iterator adapters are outside the fragment the
    // extraction translates.
    let mut total = 0;
    let mut i = 0;
    while i < words.len() {
        total += words[i].len();
        i += 1;
    }
    total + words.len().saturating_sub(1)
}

/// Whether `words` fit both bounds.
pub fn fits(words: &[String]) -> bool {
    words.len() <= ARGV_WORDS_MAX && joined_len(words) <= ARGV_BYTES_MAX
}
