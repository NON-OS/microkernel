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

//! The NIC device net.core hands smoltcp: driver calls, RX batching and TX tokens.

pub mod batch_call;
pub mod batch_frames;
pub mod batch_served;
pub mod budget;
pub mod capabilities;
pub mod dns_gate;
pub mod dns_reply;
pub mod learned_bound;
pub mod link_up;
pub mod mac;
pub mod nic_device;
pub mod poll_window;
pub mod read_mac;
pub mod receive;
pub mod rx;
pub mod rx_batch;
pub mod rx_learned;
pub mod rx_probe;
pub mod rx_seq;
pub mod rx_summary;
pub mod rx_token;
pub mod transmit;
pub mod tx;
pub mod tx_hold;
pub mod tx_seq;
pub mod tx_token;
pub mod types;

pub use budget::DEVICE_CALL_MS;
pub use link_up::link_up;
pub use read_mac::mac;
pub use types::NicDevice;
