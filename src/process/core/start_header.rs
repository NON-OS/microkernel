// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The start header the environment travels in: `\x01nonos-start/1`, its
//! words, a lone `\x01`, then the arguments, as nonos-std
//! (`sys/args/nonos.rs`) and crt1 (`crt1.c`) read it. The kernel makes one in
//! front of the words of a tool, and reads the `env=` words of one a caller
//! made, both through the rule of `start_env.rs`. Pure, for the host proofs.

use alloc::{string::String, vec::Vec};

use super::argv_bound::{joined_len, ARGV_BYTES_MAX, ARGV_WORDS_MAX};
use super::start_env::{entries, EnvRefused, StartEnv, ENV_BYTES_MAX, ENV_VARS_MAX};

pub(super) const MAGIC: &str = "\u{1}nonos-start/1";
const END: &str = "\u{1}";
const ENV_WORD: &str = "env=";
/// What `set_argv` puts after the magic word on aarch64 (`cpu/start_words.rs`),
/// `hwcap=` and `hwcap2=` with 16 hex digits and a NUL each, kept free on
/// every arch so the fit is one rule.
const HWCAP_WORDS: usize = "hwcap=".len() + 17 + "hwcap2=".len() + 17;
/// Those words, counted against `ARGV_WORDS_MAX` beside a header.
pub(super) const HWCAP_COUNT: usize = 2;

// A header full to every bound still leaves the arguments room in the blob.
const _: () = assert!(
    MAGIC.len()
        + 1
        + ENV_BYTES_MAX
        + ENV_WORD.len() * ENV_VARS_MAX
        + END.len()
        + HWCAP_WORDS
        + 1024
        <= ARGV_BYTES_MAX
);
// And leaves the arguments words: the magic, the end and hwcap words.
const _: () = assert!(2 + ENV_VARS_MAX + HWCAP_COUNT + 512 <= ARGV_WORDS_MAX);

impl StartEnv {
    /// The `env=` words of a leading start header in `argv`, the words as the
    /// caller sent them; an argv with no header carries none.
    ///
    /// # Errors
    /// `Malformed` for a header with no end word, which crt1 and nonos-std
    /// read apart, or a word in it that is not UTF-8; `Malformed` or
    /// `TooBig` when its `env=` words break the rule, `TooBig` when the
    /// kernel hwcap words would not fit beside it.
    pub fn of_header(argv: &[&[u8]]) -> Result<Self, EnvRefused> {
        if argv.first().copied() != Some(MAGIC.as_bytes()) {
            return Ok(Self::default());
        }
        let end = argv.iter().position(|w| *w == END.as_bytes()).ok_or(EnvRefused::Malformed)?;
        let header = argv.get(1..end).unwrap_or(&[]);
        if header.iter().any(|w| core::str::from_utf8(w).is_err()) {
            return Err(EnvRefused::Malformed);
        }
        let joined =
            argv.iter().try_fold(HWCAP_WORDS, |n: usize, w| n.checked_add(w.len())?.checked_add(1));
        if !matches!(joined, Some(n) if n <= ARGV_BYTES_MAX + 1) {
            return Err(EnvRefused::TooBig);
        }
        entries(header.iter().filter_map(|w| w.strip_prefix(ENV_WORD.as_bytes()))).map(Self)
    }

    /// Whether their header and `args_len` bytes of arguments fit `ARGV_BYTES_MAX`.
    #[must_use]
    pub fn fits_beside(&self, args_len: usize) -> bool {
        // A NUL after the magic and end words and after each env= word.
        let header =
            self.0.iter().try_fold(MAGIC.len() + END.len() + 2 + HWCAP_WORDS, |n: usize, e| {
                n.checked_add(ENV_WORD.len())?.checked_add(e.len())?.checked_add(1)
            });
        let header = if self.0.is_empty() { Some(0) } else { header };
        matches!(header.and_then(|h| h.checked_add(args_len)), Some(n) if n <= ARGV_BYTES_MAX)
    }

    /// Whether their header and the words `user` fit both bounds of an argv.
    #[must_use]
    pub fn fits_with(&self, user: &[String]) -> bool {
        let header = if self.0.is_empty() { 0 } else { 2 + self.0.len() + HWCAP_COUNT };
        self.fits_beside(joined_len(user)) && header + user.len() <= ARGV_WORDS_MAX
    }

    /// `user` behind a header of these variables, or `user` as it is for none.
    #[must_use]
    pub fn start_words(self, user: Vec<String>) -> Vec<String> {
        if self.0.is_empty() {
            return user;
        }
        let env = self.0.into_iter().map(|e| [ENV_WORD, &e].concat());
        let header = [String::from(MAGIC)].into_iter().chain(env).chain([String::from(END)]);
        header.chain(user).collect()
    }
}
