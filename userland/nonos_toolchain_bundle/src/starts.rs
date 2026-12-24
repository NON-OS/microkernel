// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The release table `nonos-ts/1` (adr/0024, start table): a 16-byte
//! header and up to 64 rows sorted by program name. The seal writes it with
//! `write_starts` and the kernel build reads it with `parse_starts`, so the
//! two can never disagree on what a table admits.

use alloc::vec::Vec;

use crate::start_error::StartsError;
use crate::start_row::{StartRow, START_ROW_LEN};

pub const STARTS_MAGIC: [u8; 8] = *b"NONOSTS1";
pub const STARTS_VERSION: u32 = 1;
pub const STARTS_HEADER_LEN: usize = 16;
/// Rows a table holds at most, as many as the bundles a kernel holds.
pub const MAX_STARTS: usize = 64;

fn index(i: usize) -> u32 {
    u32::try_from(i).unwrap_or(u32::MAX)
}

/// The rows of a table, which must be whole, sorted and in bounds.
///
/// # Errors
///
/// `Length` for fewer bytes than the header or a length that is not the
/// header and its rows; `Magic`; `Version`; `Count` past `MAX_STARTS`;
/// `Order` for a program name not strictly after the one before; or the
/// refusal of a row.
pub fn parse_starts(file: &[u8]) -> Result<Vec<StartRow>, StartsError> {
    let length = StartsError::Length(u64::try_from(file.len()).unwrap_or(u64::MAX));
    let (header, body) = file.split_at_checked(STARTS_HEADER_LEN).ok_or(length)?;
    // The split left exactly 16 bytes of header, so the fallback is never
    // taken; were it, a version of zero would refuse the table.
    let word = |at: usize| {
        let b = header.get(at..at.saturating_add(4)).and_then(|b| b.try_into().ok());
        b.map_or(0, u32::from_le_bytes)
    };
    if header.get(..8) != Some(&STARTS_MAGIC[..]) {
        return Err(StartsError::Magic);
    }
    if word(8) != STARTS_VERSION {
        return Err(StartsError::Version(word(8)));
    }
    let count = word(12);
    let rows = usize::try_from(count).map_err(|_| StartsError::Count(count))?;
    if rows > MAX_STARTS {
        return Err(StartsError::Count(count));
    }
    if rows.checked_mul(START_ROW_LEN) != Some(body.len()) {
        return Err(length);
    }
    let mut out: Vec<StartRow> = Vec::with_capacity(rows);
    // The length check above left no remainder past the whole rows.
    for (i, raw) in body.as_chunks::<START_ROW_LEN>().0.iter().enumerate() {
        let row = StartRow::from_bytes(raw, index(i))?;
        if out.last().is_some_and(|r| r.program.as_str() >= row.program.as_str()) {
            return Err(StartsError::Order(index(i)));
        }
        out.push(row);
    }
    Ok(out)
}

/// The table of `rows`, sorted by program name.
///
/// # Errors
///
/// `Count` past `MAX_STARTS`, `Order` for two rows of one program, or
/// the range refusal of a row, its index the one it has once sorted.
pub fn write_starts(rows: &[StartRow]) -> Result<Vec<u8>, StartsError> {
    if rows.len() > MAX_STARTS {
        return Err(StartsError::Count(index(rows.len())));
    }
    let mut sorted: Vec<&StartRow> = rows.iter().collect();
    sorted.sort_by(|a, b| a.program.as_str().cmp(b.program.as_str()));
    if let Some(i) = sorted.windows(2).position(|w| w[0].program == w[1].program) {
        return Err(StartsError::Order(index(i).saturating_add(1)));
    }
    let bytes =
        sorted.len().checked_mul(START_ROW_LEN).and_then(|n| n.checked_add(STARTS_HEADER_LEN));
    let mut out = Vec::with_capacity(bytes.unwrap_or(STARTS_HEADER_LEN));
    out.extend_from_slice(&STARTS_MAGIC);
    out.extend_from_slice(&STARTS_VERSION.to_le_bytes());
    out.extend_from_slice(&index(sorted.len()).to_le_bytes());
    for (i, row) in sorted.iter().enumerate() {
        row.check(index(i))?;
        out.extend_from_slice(&row.to_bytes());
    }
    Ok(out)
}
