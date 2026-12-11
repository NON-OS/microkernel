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

//! The rtl8169 op codes: healthcheck, link status, MAC address, TX packet,
//! RX packet and stats (op 7, as 6 is the receive batch).

pub(in super::super) const OP_HEALTHCHECK: u16 = 1;
pub(in super::super) const OP_LINK_STATUS: u16 = 2;
pub(in super::super) const OP_MAC_ADDRESS: u16 = 3;
pub(in super::super) const OP_TX_PACKET: u16 = 4;
pub(in super::super) const OP_RX_PACKET: u16 = 5;
/// 7, as the capsule now serves it; 6 is the receive batch.
pub(in super::super) const OP_STATS: u16 = 7;
