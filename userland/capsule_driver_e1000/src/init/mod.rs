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

//! Programming a claimed part: reset, station address, receive and
//! transmit setup, link up, and the suspend and resume pair.

mod finish;
mod hold;
mod link_up;
mod mac_filter;
mod reset;
mod reset_part;
mod run;
mod rx_setup;
mod start;
mod station_address;
mod suspend;
mod tx_setup;

pub use finish::finish;
pub use reset_part::run as reset_part;
pub use suspend::{resume, suspend};
