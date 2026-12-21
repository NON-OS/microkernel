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

//! One received frame: interrupt errors seen first, then the next slot
//! the chip let go of, copied out within the Ethernet bound, and handed
//! back.

use super::rearm::rearm;
use crate::constants::queue::{BUFFER_SIZE, RX_DESC_COUNT};
use crate::constants::regs::{DESC_FS, DESC_LEN_MASK, DESC_LS, DESC_OWN, DESC_RX_RES};
use crate::constants::regs::{ISR_ENABLED, ISR_RER};
use crate::constants::MAX_ETHERNET_FRAME;
use crate::queue::desc::desc;
use crate::regmap::{ack, read_events};
use crate::setup::Driver;

pub fn recv_one(driver: &mut Driver, out: &mut [u8]) -> Result<Option<usize>, &'static str> {
    let isr = read_events(&driver.regs, driver.chip.ver);
    if isr != 0 {
        ack(&driver.regs, driver.chip.ver, isr & ISR_ENABLED as u32);
    }
    if (isr & ISR_RER as u32) != 0 {
        return Err("rtl8169 rx interrupt error");
    }
    let idx = driver.rx.cur;
    // SAFETY: `cur` is held below RX_DESC_COUNT, inside the mapped ring.
    let d = unsafe { desc(driver.rx.desc_va, idx) };
    if (d.opts1 & DESC_OWN) != 0 {
        return Ok(None);
    }
    // The frame bytes are read only after OWN was seen clear.
    nonos_libc::dma_rmb();
    let len = (d.opts1 & DESC_LEN_MASK) as usize;
    // A frame the MAC completed with its error summary set is dropped, as
    // Linux rtl_rx drops it: AcceptErr is clear, but chips still hand some up.
    if (d.opts1 & (DESC_FS | DESC_LS)) != (DESC_FS | DESC_LS)
        || d.opts1 & DESC_RX_RES != 0
        || len <= 4
        || len > BUFFER_SIZE
        || len - 4 > MAX_ETHERNET_FRAME
        || len - 4 > out.len()
    {
        // The part has already moved past this slot; staying on it left the
        // cursor one behind the part until the whole ring had filled again.
        rearm(driver, idx);
        driver.rx.cur = (idx + 1) % RX_DESC_COUNT;
        return Err("rtl8169 rx descriptor error");
    }
    let frame_len = len - 4;
    // SAFETY: slot `idx` of the buffer grant is BUFFER_SIZE bytes and
    // `frame_len` was held below it and below `out.len()` above.
    unsafe {
        core::ptr::copy_nonoverlapping(
            driver.rx.buffer_va(idx) as *const u8,
            out.as_mut_ptr(),
            frame_len,
        );
    }
    rearm(driver, idx);
    driver.rx.cur = (idx + 1) % RX_DESC_COUNT;
    Ok(Some(frame_len))
}
