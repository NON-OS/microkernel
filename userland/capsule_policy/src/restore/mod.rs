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

//! Restoring what first-boot setup kept on an earlier boot.

mod apply;
mod awaits;
pub mod chosen;
mod stage;
mod tick;
mod values;

pub use tick::{settled, store_whole, tick};

/// True when a read of `field` must wait for the restore (`awaits`).
pub fn awaits_restore(field: nonos_policy_proto::Field) -> bool {
    awaits::awaits(field, settled())
}
