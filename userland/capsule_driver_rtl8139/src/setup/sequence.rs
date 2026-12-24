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

use nonos_libc::{mk_device_release, Deadline};

use crate::constants::dma::TX_HANG_MS;
use crate::constants::MAC_LEN;
use crate::discover::Found;
use crate::pio::Pio;

use super::driver::Driver;
use super::{claim, dma, pci, pio_grant, LinkSaid};

/// Claim the card discovery found, with Bus Master off until the bring-up
/// has reset the part, and take its grants. A failing step gives back what
/// the earlier ones took.
pub fn run(dev: Found) -> Result<Driver, &'static str> {
    let epoch = claim::claim(dev.device_id)?;
    if let Err(e) = pci::command(dev.device_id, epoch, false) {
        let _ = mk_device_release(dev.device_id);
        return Err(e);
    }
    let pio = pio_grant::grant(dev, epoch)?;
    let (rx, tx) = dma::map_all(dev.device_id, epoch, &pio)?;
    Ok(Driver {
        device_id: dev.device_id,
        claim_epoch: epoch,
        rx_user_va: rx.user_va,
        rx_device_addr: rx.device_addr,
        tx_user_va: tx.user_va,
        tx_device_addr: tx.device_addr,
        rx_offset: 0,
        tx_cur: 0,
        tx_dirty: 0,
        pio: Pio::new(pio.grant_id),
        mac: [0u8; MAC_LEN],
        tx_watch: Deadline::after_ms(TX_HANG_MS),
        link_said: LinkSaid::new(),
    })
}
