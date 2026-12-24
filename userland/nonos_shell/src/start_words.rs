// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The words of a tool start with an environment, held to the word bound of
//! the kernel before the call: `MkToolRun` puts the start header in front of
//! the words (`src/process/core/start_header.rs`), and the shell says why
//! here rather than show only the E2BIG the kernel would answer.

use alloc::vec::Vec;

use crate::start_env::ENV_REFUSED;

/// The most words an argv may hold (`src/process/core/argv_bound.rs`), kept
/// equal by `scripts/check_argv_bound.py`.
pub const ARGV_WORDS_MAX: usize = 1024;
/// The hwcap words the kernel adds behind a header, counted on every arch.
const HWCAP_COUNT: usize = 2;

/// Whether the header of `env` and the words of the NUL-joined `argv` fit,
/// counted as the kernel counts them: the header opens and closes with a
/// word of its own, and an empty argument is no word.
///
/// # Errors
/// `ENV_REFUSED` when they do not. No environment means no header, so
/// the kernel alone holds the words then.
pub fn words_fit(env: &[Vec<u8>], argv: &[u8]) -> Result<(), &'static [u8]> {
    if env.is_empty() {
        return Ok(());
    }
    let words = argv.split(|&b| b == 0).filter(|w| !w.is_empty()).count();
    let header = 2 + env.len() + HWCAP_COUNT;
    if header + words <= ARGV_WORDS_MAX {
        Ok(())
    } else {
        Err(ENV_REFUSED)
    }
}
