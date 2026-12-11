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

//! Process a packet this capsule built with the reference implementation.
//!
//! A mixnet drops what it cannot read and says nothing, so a packet that is
//! wrong anywhere looks the same as one that was never sent: no reply. This
//! runs the packet through the real Sphinx code hop by hop with keys held on
//! both sides, so a fault is reported at the layer it happens on instead of
//! being inferred from silence twenty seconds later.

mod dump;
mod fixture;
mod reference;
mod reply_block;
mod route;

pub use dump::{dump_message, dump_payload};
pub use reference::reference_packet;
pub use reply_block::check_surb;
pub use route::run;
