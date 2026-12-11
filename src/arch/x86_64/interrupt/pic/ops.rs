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

//! Re-exports the PIC operations: auto-EOI and special mask mode toggles,
//! IRR and ISR reads, saved mask restore, and `dump` and `status`.

pub use super::ops_aeoi::{disable_aeoi, enable_aeoi};
pub(crate) use super::ops_isr::read_isr_internal;
pub use super::ops_isr::{read_irr, read_isr};
pub use super::ops_reinit::restore_saved_masks;
pub use super::ops_smm::{disable_smm, enable_smm};
pub use super::ops_status::{dump, status, PicStatus};
