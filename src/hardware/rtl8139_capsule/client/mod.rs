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

//! The Realtek of the kernel RTL8139 NIC driver client: declares the health,
//! link, MAC, RX, TX and stats request modules, sequence, status mapping
//! and transport, and re-exports the calls.

mod healthcheck;
mod link_status;
mod mac_address;
mod rx_packet;
mod seq;
mod stats;
mod status_map;
mod transport;
mod tx_packet;

pub(super) use transport::REPLY_INBOX;

pub use healthcheck::healthcheck;
pub use link_status::link_status;
pub use mac_address::mac_address;
pub use rx_packet::{rx_packet, RxPacket};
pub use stats::{stats, Rtl8139Stats};
pub use tx_packet::tx_packet;
