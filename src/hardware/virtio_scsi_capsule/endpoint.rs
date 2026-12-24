// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The virtio-scsi capsule's endpoint on the block wire.

use super::state::STATE;
use crate::hardware::block_device::wire::{Endpoint, Slot, MAX_UNITS};

/// The kernel inbox the capsule replies to; its manifest's reply endpoint.
pub(super) const REPLY_INBOX: &str = "endpoint.4294967356";

static SLOT: Slot = Slot::new();

/// driver.virtio_scsi0 on the block wire.
pub static ENDPOINT: Endpoint = Endpoint {
    shown: "virtio-scsi (driver.virtio_scsi0)",
    service: "driver.virtio_scsi0",
    sender: "kernel.driver_virtio_scsi",
    reply_inbox: REPLY_INBOX,
    state: &STATE,
    // The driver numbers each disk it finds a unit; the block layer keeps
    // state for the first MAX_UNITS.
    units: MAX_UNITS as u16,
    slot: &SLOT,
};
