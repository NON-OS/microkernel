// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The argument words a tool start hands its tool, and the one blob it
//! refuses. A program reads a start header from the first word it receives:
//! "\x01nonos-start/1", then cwd= and env= words, then a lone "\x01"
//! (userland/nonos_musl/overlay/crt/crt1.c, toolchain/nonos-std/sys/args/
//! nonos.rs). Only the start rule of a parent may set where a tool starts and
//! what it is given, so a blob whose first word reaching the tool begins with
//! 0x01 is refused. The test runs on the words after empty ones are dropped,
//! the words the tool receives, so a leading empty word cannot carry a header
//! past it (ADR 0006, the plan side run page). The environment a caller
//! gives `MkToolRun` goes in a header the kernel makes in front of these
//! words (`run.rs`, `process/core/start_header.rs`).

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use crate::process::core::argv_text::text_words;

/// The first byte of the start header and of the word that ends it.
pub(super) const START_MARK: u8 = 0x01;

/// Why a blob of words was refused: EINVAL either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Refused {
    /// Its first word is in the form of a start header.
    StartHeader,
    /// A word is not UTF-8 (`argv_text.rs`).
    NotText,
}

/// The words of the NUL separated blob `argv` as the tool receives them:
/// empty words dropped, each the text it was sent as. `NotText` for a word
/// that is not UTF-8, `StartHeader` when the first word begins with
/// `START_MARK`.
pub(super) fn tool_words(argv: &[u8]) -> Result<Vec<String>, Refused> {
    let raw: Vec<&[u8]> = argv.split(|&b| b == 0).filter(|s| !s.is_empty()).collect();
    let words = text_words(&raw).ok_or(Refused::NotText)?;
    match words.first().and_then(|w| w.as_bytes().first()) {
        Some(&START_MARK) => Err(Refused::StartHeader),
        _ => Ok(words),
    }
}
