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

//! NIC driver ops (link status, MAC, TX, RX, RX batch), the NNET and NDHC magics,
//! version 1 and the 20-byte header length.

pub const MAGIC_NNET: u32 = 0x4E4E_4554;
pub const MAGIC_NDHC: u32 = 0x4E44_4843;
pub const VERSION: u16 = 1;
pub const HDR_LEN: usize = 20;

pub const OP_LINK_STATUS: u16 = 2;
pub const OP_MAC_ADDRESS: u16 = 3;
pub const OP_TX_PACKET: u16 = 4;
pub const OP_RX_PACKET: u16 = 5;
/// Every frame the driver holds, in one reply; see device::rx_batch.
pub const OP_RX_BATCH: u16 = 6;

pub const OP_LEASE_STATUS: u16 = 3;
/// What the bound network is known to reach, in one byte
/// (server/handlers/dns/reach.rs): 0 not yet known, 1 out, 2 no internet.
pub const OP_REACH: u16 = 6;
/// The Wi-Fi state, in one byte (autojoin/wifi_state.rs): 0 not known yet,
/// 1 no card started, 2 off, 3 searching, 4 joining, 5 joined.
pub const OP_WIFI: u16 = 7;
/// Whether the bound network wants the person to sign in on a page of its
/// own before it leads anywhere, in one byte: 1 it does, 0 not known to.
pub const OP_SIGN_IN: u16 = 8;
