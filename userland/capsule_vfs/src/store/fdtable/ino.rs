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
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Inode numbers: one per file, fixed for as long as the file is there, so
//! two stats of one file, through any path or handle, agree, and a runtime
//! same-file test (os.SameFile in Go, a C program comparing st_ino) holds.
//! The index of a file in the table moves when an earlier one is removed, so the
//! number is stamped at creation instead. A rename keeps it; a copy is a new
//! file and gets its own.

use core::sync::atomic::{AtomicU64, Ordering};

use super::types::{Store, StoreError, StoreResult};

/// The root, which the table holds no entry for.
pub const ROOT_INO: u64 = 1;
/// /pkg entries take numbers with this bit set, from their path, so they
/// never meet a number the counter hands out.
const PKG_BIT: u64 = 1 << 63;
/// /toolchains entries take numbers with this bit set and the top one clear.
const BUNDLE_BIT: u64 = 1 << 62;

/// The next number to stamp. One counter for the process: the store serves
/// one request at a time, and numbers are never reused within a boot.
static NEXT: AtomicU64 = AtomicU64::new(ROOT_INO + 1);

pub(super) fn next() -> u64 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}

impl Store {
    /// The inode number of `path`.
    pub fn ino(&self, path: &str) -> StoreResult<u64> {
        if path == "/" {
            return Ok(ROOT_INO);
        }
        if let Some(rel) = crate::pkg::rel(path) {
            // The drive is read-only and mounted once, so its paths are
            // fixed for the boot and a number made from one is too.
            self.pkg.stat(rel)?;
            return Ok(PKG_BIT | fnv(path.as_bytes()));
        }
        if crate::store::toolchains::under(path) {
            // The bundles are fixed for the boot, as the drive is; their own
            // bit keeps a number apart from every /pkg one.
            self.bundles.stat(path)?;
            return Ok(BUNDLE_BIT | (fnv(path.as_bytes()) & (BUNDLE_BIT - 1)));
        }
        let idx = self.find(path).ok_or(StoreError::NotFound)?;
        Ok(self.files[idx].ino)
    }
}

/// FNV-1a over the path, cut to 63 bits.
fn fnv(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in bytes {
        h = (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h & !PKG_BIT
}
