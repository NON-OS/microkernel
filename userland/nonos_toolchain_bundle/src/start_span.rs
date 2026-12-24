// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! What one start stages: its image, and past the last page a scratch of
//! the chunk hashes of its bundle, one chunk and one bounce (the route page
//! of the start amendment). The kernel build holds this to the broker class
//! before any row is baked, and the route holds it again at step 10.

use crate::header::align;
use crate::layout::{CHUNK, HASH_LEN};
use crate::record::Record;

/// The bounce a disk read lands in: 64 sectors of 512 bytes, the step of
/// the kernel read (src/fs/toolchains/fetch.rs holds itself to this).
pub const START_BOUNCE: u64 = 64 * 512;

/// The bytes a start of `len` image bytes from the bundle of `record`
/// stages, image and hashes each rounded to a page; None past u64.
#[must_use]
pub fn start_span(len: u64, record: &Record) -> Option<u64> {
    let hashes = record.chunk_count().checked_mul(HASH_LEN as u64)?;
    align(len)?.checked_add(align(hashes)?)?.checked_add(CHUNK)?.checked_add(START_BOUNCE)
}
