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

//! The 8259 PIC driver: init, masking, EOI, IRR/ISR reads and status.

pub mod constants;
pub mod eoi;
pub mod error;
pub mod init;
mod io;
pub mod mask;
mod mask_bulk;
mod mask_ops;
pub mod ops;
mod ops_isr;
mod ops_status;
pub mod state;

pub use constants::{CASCADE_IRQ, MAX_IRQ, SPURIOUS_IRQ_MASTER, SPURIOUS_IRQ_SLAVE};
pub use eoi::eoi;
pub use error::{PicError, PicResult};
pub use init::{init, init_default};
pub use mask::{get_masks, mask, unmask};
pub use ops::{dump, read_irr, read_isr, status, PicStatus};
pub use state::{is_disabled, is_initialized};
