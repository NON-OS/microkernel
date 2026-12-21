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

//! The Ethernet frame bounds, and the virtio-net header that comes before
//! every frame in both its forms.

/// The shortest frame that still carries a whole Ethernet header.
pub const ETH_HEADER_LEN: usize = 14;
/// What a shorter frame is padded to on the wire.
pub const MIN_ETHERNET_FRAME: usize = 60;
const MTU: usize = 1500;
/// The longest frame handed either way. A device may report more (a jumbo
/// bridge, a hostile used length); such a frame is dropped, never passed on.
pub const MAX_ETHERNET_FRAME: usize = MTU + ETH_HEADER_LEN;

pub const VIRTIO_NET_HDR_LEN: usize = 10;
// Under VIRTIO_F_VERSION_1 struct virtio_net_hdr always ends in num_buffers,
// merged receive buffers or not: 12 bytes ahead of every frame, both ways.
pub const VIRTIO_NET_HDR_LEN_V1: usize = 12;

pub const MAC_LEN: usize = 6;
