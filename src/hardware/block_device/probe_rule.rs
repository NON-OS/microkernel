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
//! What the boot-matrix disk probe says after a try (probe.rs): one store
//! sector read from the disk the block layer chose, set beside the same
//! sector of the loader's copy, which the loader read from that disk. The
//! block layer refuses at once while a driver cannot answer yet, so a
//! refused read is tried again each second, and given up after a minute.
//! Pure, so the host proofs hold it.

/// The first sector of the store, the one MkStoreRead starts at.
pub(super) const PROBE_LBA: u64 = 256;
/// How long refused reads are tried again before the probe says so.
pub(super) const GIVE_UP_MS: u64 = 60_000;

pub(super) const MATCHES: &str =
    "[DISK-PROBE] a store sector read from the disk matches the loader's copy";
pub(super) const DIFFERS: &str =
    "[DISK-PROBE] a store sector read from the disk differs from the loader's copy";
pub(super) const SILENT: &str = "[DISK-PROBE] the disk gave no store sector in a minute";
pub(super) const NO_COPY: &str = "[DISK-PROBE] no loader copy of the store to compare with";
pub(super) const REFUSED: &str =
    "[DISK-PROBE] the block layer refused the probe as a caller, so it asked no disk";

/// The line a try ends with, or None to try again: `read` whether the disk
/// gave the sector, `same` whether it equals the copy, `caller` whether the
/// read was refused as a refusal of the caller (refusal.rs), which no wait changes,
/// `waited_ms` since the first try.
pub(super) const fn said(
    read: bool,
    same: bool,
    caller: bool,
    waited_ms: u64,
) -> Option<&'static str> {
    match (read, same) {
        (true, true) => Some(MATCHES),
        (true, false) => Some(DIFFERS),
        (false, _) if caller => Some(REFUSED),
        (false, _) if waited_ms >= GIVE_UP_MS => Some(SILENT),
        (false, _) => None,
    }
}
