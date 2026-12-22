// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hash of one chunk of a body, as the packer writes it and the kernel
//! checks it, so an installer that copies a bundle hashes its chunks the
//! same way.

use crate::layout::HASH_LEN;

/// BLAKE3 of `bytes`, one chunk of a body: 64 KiB, or less for the last.
#[must_use]
pub fn chunk_hash(bytes: &[u8]) -> [u8; HASH_LEN] {
    *blake3::hash(bytes).as_bytes()
}
