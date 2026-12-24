// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! One row of the release table, 128 bytes: the program, the bundle that
//! holds its image, where the image lies in the body of that bundle, and
//! the BLAKE3 of the manifest the seal signed for it.

use crate::layout::NAME_LEN;
use crate::name::Name;
use crate::program::Program;
use crate::start_error::StartsError;

pub const START_ROW_LEN: usize = 128;
/// Images start on a page, so a start maps the body it stages as it lies.
pub const START_ALIGN: u64 = 4096;
/// The most a start stages, the broker class of the stage books.
pub const START_IMAGE_MAX: u64 = 256 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StartRow {
    pub program: Program,
    pub bundle: Name,
    pub offset: u64,
    pub len: u64,
    pub manifest: [u8; 32],
}

impl StartRow {
    #[must_use]
    pub fn to_bytes(&self) -> [u8; START_ROW_LEN] {
        let mut out = [0u8; START_ROW_LEN];
        out[..NAME_LEN].copy_from_slice(self.program.field());
        out[32..64].copy_from_slice(self.bundle.field());
        out[64..72].copy_from_slice(&self.offset.to_le_bytes());
        out[72..80].copy_from_slice(&self.len.to_le_bytes());
        out[80..112].copy_from_slice(&self.manifest);
        out
    }

    /// The row in `raw`, row `i` of its table, each field held to its rule.
    ///
    /// # Errors
    ///
    /// The `StartsError` of the first field that breaks, carrying `i`.
    pub fn from_bytes(raw: &[u8; START_ROW_LEN], i: u32) -> Result<StartRow, StartsError> {
        let long = |at: usize| {
            let mut b = [0u8; 8];
            b.copy_from_slice(&raw[at..at + 8]);
            u64::from_le_bytes(b)
        };
        if raw[112..].iter().any(|&b| b != 0) {
            return Err(StartsError::Reserved(i));
        }
        let program = Program::from_field(&raw[..NAME_LEN]).ok_or(StartsError::Program(i))?;
        let bundle = Name::from_field(&raw[32..64]).map_err(|_| StartsError::Bundle(i))?;
        let mut manifest = [0u8; 32];
        manifest.copy_from_slice(&raw[80..112]);
        let row = StartRow { program, bundle, offset: long(64), len: long(72), manifest };
        row.check(i)?;
        Ok(row)
    }

    /// The range rules, which the writer holds a row to as the parser does.
    pub(crate) fn check(&self, i: u32) -> Result<(), StartsError> {
        if !self.offset.is_multiple_of(START_ALIGN) {
            return Err(StartsError::Offset(i));
        }
        if self.len == 0 || self.len > START_IMAGE_MAX {
            return Err(StartsError::Size(i));
        }
        self.offset.checked_add(self.len).map(|_| ()).ok_or(StartsError::Overflow(i))
    }
}
