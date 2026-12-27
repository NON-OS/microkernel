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

//! The two kernel reads the System screen makes as it paints: the boot
//! census's lines and the battery word the bar reads. Kept here, beside the
//! other reads, so the screens stay pure and paint on the host.

/// MkBootCensus into `out`: the bytes written, or a negative errno.
pub fn boot_census(out: &mut [u8]) -> i64 {
    nonos_libc::mk_boot_census(out)
}

/// MkBatteryStatus form 1, as `battery::rows` takes it.
pub fn battery_state() -> i64 {
    nonos_libc::mk_battery_state()
}

pub use nonos_libc::boot_aggregate::Aggregate;

/// What the kernel did with the boot aggregate, or `None` when it did not say.
pub fn boot_aggregate() -> Option<Aggregate> {
    nonos_libc::boot_aggregate::boot_aggregate()
}
