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

//! The GICv3 CPU interface through the ICC_*_EL1 system registers:
//! acknowledge and EOI, priority mask, binary point, group enables and SGIs.

mod ack;
mod binary_point;
mod constants;
mod init;
mod priority;
mod sgi;
mod sgi_write;

pub use ack::{
    acknowledge_group0, acknowledge_interrupt, drop_priority, end_group0, end_interrupt,
};
pub use binary_point::{binary_point, set_binary_point};
pub use init::{enable_group0, init};
pub use priority::{running_priority, set_priority_mask};
pub use sgi::{send_sgi, send_sgi_all_others};
