// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The kernel memory the chunk hashes of the baked bundles take (adr/0024,
//! trust, "The calls"). The kernel holds the hashes of a bundle for the
//! boot from its first read, so the build sums them over the records and
//! refuses records past the budget.

use crate::layout::HASH_LEN;
use crate::record::Record;

/// Bytes of chunk hashes the kernel may hold for the boot. A region at the
/// ceiling of the packer, 6 GiB, has 3 MiB of them.
pub const HASH_BUDGET: u64 = 4 << 20;

/// Bytes of chunk hashes of `records`, None past u64.
#[must_use]
pub fn hash_bytes(records: &[Record]) -> Option<u64> {
    records
        .iter()
        .try_fold(0u64, |sum, r| sum.checked_add(r.chunk_count().checked_mul(HASH_LEN as u64)?))
}
