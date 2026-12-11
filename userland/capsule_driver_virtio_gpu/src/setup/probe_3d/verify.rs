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
use super::ids::{PROBE_HEIGHT, PROBE_PIXEL, PROBE_RESOURCE_ID, PROBE_WIDTH, RENDER_CTX_ID};
use crate::device::cmd::{transfer_from_host_3d, Box3d};
use crate::device::ControlQueue;
use crate::state::FenceCounter;

/// Pull the rendered surface back and check the host actually wrote the clear
/// colour. An acknowledged command stream that produced no pixels fails here.
pub fn readback(q: &ControlQueue, fences: &FenceCounter, user_va: u64) -> Result<(), &'static str> {
    let region = Box3d::whole_2d(PROBE_WIDTH, PROBE_HEIGHT);
    transfer_from_host_3d(q, RENDER_CTX_ID, fences.issue(), PROBE_RESOURCE_ID, &region, 0)?;

    // SAFETY: `user_va` is the start of the DMA region of the probe, which
    // backing::map checked is at least PROBE_BYTES (16 KiB) long and which
    // stays mapped until render() releases it after this read, so the four
    // bytes lie in a live mapping, and u8 has no alignment or validity
    // bound. transfer() returned on the OK_NODATA answer of the device; the
    // command is not fenced, so the specification promises the answer, not
    // that the pixels have landed: that affects only the value, which the
    // comparison below checks, never which memory is read.
    let first = unsafe { core::slice::from_raw_parts(user_va as *const u8, 4) };
    if first != PROBE_PIXEL {
        return Err("virtio-gpu: readback pixel does not match the clear colour");
    }
    Ok(())
}
