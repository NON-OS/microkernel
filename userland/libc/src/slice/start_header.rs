// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Where the arguments start in the bytes `MkArgs` hands back. A start
//! header (`src/process/core/start_header.rs`) leads them when the starter
//! gave an environment; nonos-std and crt1 read it, a program that reads
//! its words raw through `bytes::args_into` never sees it. Pure, for the
//! host proofs.

/// The first word of a start header.
pub const START_MAGIC: &[u8] = b"\x01nonos-start/1";
/// The lone word that closes it.
pub const START_END: &[u8] = b"\x01";

/// How many leading bytes of `args`, words joined with NUL, are a closed
/// start header and the NUL after its end word. 0 with no header, and 0 for
/// one with no end word, which the kernel refuses to start, so no started
/// program is handed one.
#[must_use]
pub fn header_end(args: &[u8]) -> usize {
    let mut words = args.split(|&b| b == 0);
    if words.next() != Some(START_MAGIC) {
        return 0;
    }
    let mut at = START_MAGIC.len();
    for word in words {
        let Some(end) = at.checked_add(1).and_then(|w| w.checked_add(word.len())) else {
            return 0;
        };
        if word == START_END {
            return end.saturating_add(1).min(args.len());
        }
        at = end;
    }
    0
}
