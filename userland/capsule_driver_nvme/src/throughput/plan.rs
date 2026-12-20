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

//! What a throughput run reads and how its rate is told, kept apart from the
//! drive so the host proofs hold the arithmetic.
//!
//! The run reads up from LBA 0, so a Linux run reads the same bytes of the
//! same disk (`fio --offset=0`). A drive answers a block it holds no data for
//! without reading flash, and a range somewhere else could hold none, which
//! would measure faster than the drive is.

/// The bytes a run reads, 1 GiB: past the cache of a drive controller, and
/// seconds on a laptop drive at one command in flight.
pub const RUN_BYTES: u64 = 1 << 30;

/// The longest a run takes, in milliseconds. Requests that come in meanwhile
/// wait in the inbox, and the kernel gives up on a capsule reply after 35 s
/// (SLOW_BUDGET_MS, src/services/lifecycle/reply_wait.rs), so a slow drive
/// stops early and says how far it got. The AHCI driver runs the same plan.
pub const RUN_MS: u64 = 20_000;

/// The commands of a run: `commands` of `sectors` each, back to back from
/// LBA 0, never past the end of the namespace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Plan {
    pub sectors: u32,
    pub commands: u64,
}

impl Plan {
    /// The run for a namespace of `capacity` LBAs of `lba_size` bytes whose
    /// commands move at most `max_sectors`; None when not one fits.
    pub fn new(capacity: u64, lba_size: u32, max_sectors: u32) -> Option<Plan> {
        let per = max_sectors as u64 * lba_size as u64;
        if per == 0 {
            return None;
        }
        let span = RUN_BYTES.min(capacity.saturating_mul(lba_size as u64));
        let commands = span / per;
        (commands > 0).then_some(Plan { sectors: max_sectors, commands })
    }

    /// The bytes one command moves.
    pub fn command_bytes(&self, lba_size: u32) -> u64 {
        self.sectors as u64 * lba_size as u64
    }

    /// The first LBA of command `i`.
    pub fn lba(&self, i: u64) -> u64 {
        i.saturating_mul(self.sectors as u64)
    }
}

/// `bytes` moved in `ms` milliseconds as MB/s, 10^6 bytes as drives are
/// rated; None for a run the millisecond clock saw take no time.
pub fn mb_per_s(bytes: u64, ms: u64) -> Option<u64> {
    (ms > 0).then(|| bytes / ms / 1000)
}
