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

//! Segment handling for synchronized connections: ACKs, data and FIN.

pub(super) mod ack_range;
pub(super) mod handle_ack;
mod handle_dup_ack;
mod handle_fin;
pub(super) mod handle_payload;
pub(super) mod reply_ack;
mod resend;
mod step;

pub use step::step;
