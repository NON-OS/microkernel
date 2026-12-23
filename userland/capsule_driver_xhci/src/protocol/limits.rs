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

//! The sizes of the replies and bodies the wire carries.

pub const STATUS_LEN: usize = 4;
pub const CONTROLLER_STATUS_PAYLOAD_LEN: usize = 56;
pub const PORT_ENTRY_BYTES: usize = 8;
pub const MAX_PORTS_REPORTED: usize = 255;
pub const PORT_STATUS_HEADER_BYTES: usize = 4;
/// The longest request: an isoch OUT batch, which neither a bulk OUT nor a
/// control OUT with its data stage passes.
pub const MAX_REQUEST_PAYLOAD_LEN: usize = ISOCH_REQUEST_MAX;
const _: () = assert!(MAX_REQUEST_PAYLOAD_LEN >= BULK_HEADER_LEN + BULK_MAX);
const _: () =
    assert!(MAX_REQUEST_PAYLOAD_LEN >= CONTROL_TRANSFER_REQUEST_LEN + CONTROL_DATA_MAX as usize);
pub const SLOT_ENABLE_PAYLOAD_LEN: usize = 4;
pub const SLOT_DISABLE_PAYLOAD_LEN: usize = 1;
pub const ADDRESS_DEVICE_REQUEST_LEN: usize = 2;
pub const ADDRESS_DEVICE_REPLY_LEN: usize = 8;
pub const ADDRESS_ROUTED_REQUEST_LEN: usize = 9;
pub const CONFIGURE_HUB_REQUEST_LEN: usize = 4;
pub const DEVICE_DESCRIPTOR_REQUEST_LEN: usize = 1;
pub const DEVICE_DESCRIPTOR_REPLY_LEN: usize = 18;
pub const CONFIG_DESCRIPTOR_REQUEST_LEN: usize = 4;
pub const CONFIG_DESCRIPTOR_REPLY_PREFIX: usize = 4;
pub const CONTROL_TRANSFER_REQUEST_LEN: usize = 10;
pub const CONTROL_TRANSFER_REPLY_PREFIX: usize = 2;
/// The largest control data stage, configuration descriptors included: one
/// page, so its one TRB never crosses a 64 KiB boundary, and the reply
/// fits the server's buffer.
pub const CONTROL_DATA_MAX: u16 = 4096;
pub const ALLOC_TRANSFER_RING_REQUEST_LEN: usize = 6;
pub const ALLOC_TRANSFER_RING_REPLY_LEN: usize = 4;
pub const INTERRUPT_IN_REQUEST_LEN: usize = 4;
pub const INTERRUPT_IN_REPLY_PREFIX: usize = 2;
/// The longest interrupt-IN read the controller takes: three packets of
/// 1024 bytes, the most an interrupt endpoint of any speed moves in one
/// service interval. Each report is armed at its endpoint's own payload.
pub const INTERRUPT_PAYLOAD_MAX: u16 = 3072;
/// One bulk transfer moves at most one page: the slot's DMA buffer.
pub const BULK_MAX: usize = 4096;
pub const BULK_HEADER_LEN: usize = 4;
pub const CONFIGURE_BULK_REQUEST_LEN: usize = 8;
pub const RESET_BULK_REQUEST_LEN: usize = 2;
pub const CONFIGURE_ISOCH_REQUEST_LEN: usize = 8;
/// An isoch OUT batch: `slot, dci, packets, 0`, a u16 length per packet,
/// then the packets' bytes, at most ISOCH_MAX of them.
pub const ISOCH_HEADER_LEN: usize = 4;
/// Two batches share the endpoint's ring, one in flight while the next is
/// queued, and both must fit its 63 usable TRBs (the 64th is the link).
pub const ISOCH_PACKETS_MAX: usize = 31;
pub const ISOCH_MAX: usize = 4096;
pub const ISOCH_REQUEST_MAX: usize = ISOCH_HEADER_LEN + 2 * ISOCH_PACKETS_MAX + ISOCH_MAX;
/// An isoch IN reply's bytes: a u16 length slot per packet comes first, so
/// the two together fit what a bulk IN reply carries.
pub const ISOCH_IN_MAX: usize = ISOCH_MAX - 2 * ISOCH_PACKETS_MAX;
