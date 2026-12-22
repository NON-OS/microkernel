// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The vfs heap the tables of the mounted bundles take (adr/0024, trust,
//! "At serve"). vfs holds the checked table of each bundle it mounts, a
//! part counted once, so the build sums the tables over the records and
//! refuses records past the budget, and vfs refuses a table that would
//! pass it.

use crate::record::Record;

/// Bytes of tables vfs may hold at once: about 52 000 entries of 320
/// bytes, a tenth of the heap vfs keeps beside its client budget.
pub const TABLE_BUDGET: u64 = 16 << 20;

/// Bytes of the tables of `records`, None past u64.
#[must_use]
pub fn table_bytes(records: &[Record]) -> Option<u64> {
    records.iter().try_fold(0u64, |sum, r| sum.checked_add(r.table_len))
}
