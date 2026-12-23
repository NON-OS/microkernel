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

//! An identify reply in the layout the SATA driver set and the SD reader
//! follows (`identity_parse.rs`), or `None` from a driver built before it
//! had one: the disk is still listed, by its bus and size alone. A driver
//! that does not answer at all is an error, so the check before an install
//! does not take it for a part with no name.

use super::identity_parse::{parse_ahci_identity, Identity, AHCI_IDENTIFY_LEN};
use super::no_name::unnamed;
use crate::driver::Driver;
use crate::error::BlkError;
use crate::wire::{call, decode_reply, HDR_LEN, STATUS_LEN};

pub(super) fn laid_out(driver: Driver, op: u16, port: u32) -> Result<Option<Identity>, BlkError> {
    let magic = driver.magic();
    let mut rx = [0u8; HDR_LEN + STATUS_LEN + AHCI_IDENTIFY_LEN];
    let (n, id) = call(port, magic, op, 0, &[], &mut rx)?;
    match decode_reply(&rx, n, magic, op, id) {
        Ok(body) => Ok(parse_ahci_identity(body)),
        Err(e) => unnamed(e),
    }
}
