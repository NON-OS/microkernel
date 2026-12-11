// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! A page of the reviews written here, for the City to carry: the records
//! from an index on, as many as `room` bytes hold laid out with their
//! total (`share_answer`).

use alloc::vec::Vec;

/// The bytes of an answer before its records: the total and the count.
pub const HEAD: usize = 4;

pub fn page<'a>(records: &[&'a [u8]], from: usize, room: usize) -> Vec<&'a [u8]> {
    let mut used = HEAD;
    let mut out = Vec::new();
    for r in records.iter().skip(from) {
        used = used.saturating_add(2).saturating_add(r.len());
        if used > room {
            break;
        }
        out.push(*r);
    }
    out
}
