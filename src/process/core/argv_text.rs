// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The words of an argv as the text a process is given, read once from the
//! bytes a caller sent. A word that is not UTF-8 refuses them all: replacing
//! a bad byte would make it three, so words measured against
//! `ARGV_BYTES_MAX` (`argv_bound.rs`) could pass it once installed, and the
//! install would then give the process none. Pure, for the host proofs.

use alloc::{string::String, vec::Vec};

use super::argv_bound::ARGV_WORDS_MAX;
use super::start_header::{HWCAP_COUNT, MAGIC};

/// The NUL-separated words of `args`, empty ones kept or dropped; None past
/// `ARGV_WORDS_MAX`, with the hwcap words `set_argv` adds beside a start
/// header counted on every arch. They are counted before any is kept: a
/// blob of 32 KiB of NULs would otherwise build 32769 words on the kernel
/// heap, and as many `String`s, for `set_argv` to refuse.
#[must_use]
pub fn split_words(args: &[u8], keep_empty: bool) -> Option<Vec<&[u8]>> {
    let words = args.split(|&b| b == 0).filter(move |w| keep_empty || !w.is_empty());
    let hwcap = if words.clone().next() == Some(MAGIC.as_bytes()) { HWCAP_COUNT } else { 0 };
    (words.clone().count() + hwcap <= ARGV_WORDS_MAX).then(|| words.collect())
}

/// The words of `raw` as text, each as sent; None when one is not UTF-8.
#[must_use]
pub fn text_words(raw: &[&[u8]]) -> Option<Vec<String>> {
    raw.iter().map(|w| core::str::from_utf8(w).ok().map(String::from)).collect()
}
