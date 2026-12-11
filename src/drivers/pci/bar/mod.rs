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

//! PCI BAR handling: decoding (checked and unchecked), enumeration, slot
//! bookkeeping and address validation.

mod decode;
mod info;
pub(crate) mod slots;
mod validation;

pub use decode::{decode_all_bars, decode_all_bars_unchecked, decode_bar, decode_bar_unchecked};
pub use info::{calculate_bar_alignment, enumerate_bars, is_bar_address_valid, BarInfo};
