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
//! Whether a disk controller is served and empty: its driver came up,
//! found nothing behind it to serve and left saying so (End::Empty), as
//! driver.ahci0 does on a machine whose SATA ports hold no disk. The census
//! counts such a controller with those that came up, not as missing
//! (boot_census/gather.rs).

use super::boot_class::End;
use super::boot_groups::{count, group};
use super::end_slot::ended;
use super::program_rule::same_program;

/// Whether the last driver of `program` (inventory family_driver) to end
/// said its controller holds nothing to serve.
pub fn left_empty(program: &str) -> bool {
    (0..count())
        .filter_map(|i| group(i).map(|g| (i, g)))
        .filter(|(_, g)| same_program(g.name, program))
        .any(|(i, g)| ended(i, g.state.pid()).is_some_and(|e| e.end == End::Empty))
}
