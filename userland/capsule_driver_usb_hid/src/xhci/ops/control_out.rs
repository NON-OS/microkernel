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

//! A control transfer on endpoint 0 whose data stage goes to the device:
//! the controller driver takes the stage's bytes after the setup fields,
//! as many as wLength names, and answers with the bytes it moved.

use crate::xhci::call::{call, XhciClientError};
use crate::xhci::wire::{HDR_LEN, OP_CONTROL_TRANSFER, STATUS_LEN};

use super::setup::Setup;

const SETUP_LEN: usize = 10;
/// The longest stage sent here: an output report of a few bytes.
const MAX_OUT: usize = 8;

pub fn control_out(
    xhci_port: u32,
    slot: u8,
    setup: Setup,
    data: &[u8],
) -> Result<(), XhciClientError> {
    if data.len() > MAX_OUT {
        return Err(XhciClientError::BufferTooSmall);
    }
    let mut body = [0u8; SETUP_LEN + MAX_OUT];
    body[0] = slot;
    body[2] = setup.request_type;
    body[3] = setup.request;
    body[4..6].copy_from_slice(&setup.value.to_le_bytes());
    body[6..8].copy_from_slice(&setup.index.to_le_bytes());
    // wLength is the stage itself, whatever `setup` was built with.
    body[8..10].copy_from_slice(&(data.len() as u16).to_le_bytes());
    body[SETUP_LEN..SETUP_LEN + data.len()].copy_from_slice(data);
    let mut resp = [0u8; HDR_LEN + STATUS_LEN + 2 + MAX_OUT];
    let (status, _) =
        call(xhci_port, OP_CONTROL_TRANSFER, &body[..SETUP_LEN + data.len()], &mut resp)?;
    if status != 0 {
        return Err(XhciClientError::BadResponse);
    }
    Ok(())
}
