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
//! What `checked` reads through and how a read fails: a source that fills
//! a buffer with a run of the bytes of a file, the read surface of the drive in the
//! capsule and a file in memory in capsule_tide_proofs.

/// Why a direct read did not give the bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fail {
    /// The kernel refused the read: its errno. The copying path still reads.
    Refused(i64),
    /// A block is not the one verified at open, or a whole file was not its
    //those of / catalogue.
    Changed,
}

/// Where the blocks come from: the read surface the drive writes, or on
/// the host a file in memory.
pub trait Source {
    /// `len` bytes of the `bytes`-long file from `at` into the buffer; the
    /// errno of a refusal.
    fn fill(&mut self, bytes: u64, at: u64, len: u64) -> Result<(), i64>;
    /// The first `n` bytes of the buffer as the last fill left them.
    fn view(&mut self, n: usize) -> &[u8];
}
