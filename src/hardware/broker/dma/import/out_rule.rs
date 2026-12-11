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

//! When a parked lend leaves the domain of its driver, pure: kernel_proofs::surface_import::kill_tests.
//!
//! A drive writes a lent frame until it has finished the read, and only a
//! read the driver answered says it has. A lend taken out any other way
//! (the read failed or timed out, the driver went quiet, or the reader was
//! killed and its exit drained the lend with the read still in the drive
//! queue) is parked: it stays mapped, so the late write lands where it was
//! aimed and not on an unmapped page, and its frames leave the allocator for
//! good. The driver serves one request at a time and answers each only once
//! the command under it has completed or been aborted, so the answer to any
//! request sent after the park fences the read: then the lend is unmapped.
//! A scanout import, which the device only reads, goes at once
//! (`table_rule::drain_gives_run_back`).

/// Whether the answer to a request sent at `sent_at` fences a lend parked
/// at `parked_at`: the request went out after the park, so the driver
/// served the parked read before it. Both are readings of one counter that
/// a park advances.
pub(crate) const fn fenced(parked_at: u64, sent_at: u64) -> bool {
    parked_at < sent_at
}
