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
//! The read of the image of a sleeping session, apart from the calls that make
//! it: its room asked of the heap with a call that can fail, before a byte
//! is read, so an image the heap has no room for is refused and kept.

use alloc::vec::Vec;
use tide_engine::tide::IoError;

/// The most one read call takes.
pub const READ: usize = 4 << 20;

/// The `len` bytes `read(at, into)` gives, in reads of at most READ;
/// Memory when the heap has no room for them, Device when a read fails.
pub fn whole(len: usize, mut read: impl FnMut(u64, &mut [u8]) -> i64) -> Result<Vec<u8>, IoError> {
    let mut out = Vec::new();
    out.try_reserve_exact(len).map_err(|_| IoError::Memory)?;
    out.resize(len, 0);
    let mut at = 0;
    while at < len {
        let end = (at + READ).min(len);
        match read(at as u64, &mut out[at..end]) {
            got if got > 0 => at += (got as usize).min(end - at),
            _ => return Err(IoError::Device),
        }
    }
    Ok(out)
}
