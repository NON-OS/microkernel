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

//! OP_GET_DEVICE_DESCRIPTOR: the device descriptor of an addressed slot.

use crate::controller::{get_device_descriptor, DEVICE_DESCRIPTOR_LEN};
use crate::protocol::{
    encode_response_header, write_status, Request, DEVICE_DESCRIPTOR_REPLY_LEN,
    DEVICE_DESCRIPTOR_REQUEST_LEN, E_INVAL, E_IO, RESP_HDR_LEN, STATUS_LEN,
};
use crate::server::context::Context;
use crate::server::error::reply_with_status;
use crate::server::handlers::recover::{recover_after, DCI_EP0};
pub fn handle(ctx: &mut Context, req: &Request, body: &[u8], tx: &mut [u8]) {
    if body.len() != DEVICE_DESCRIPTOR_REQUEST_LEN {
        reply_with_status(tx, req, E_INVAL);
        return;
    }
    let slot = body[0];
    let out = match ctx.driver.dma_pool.alloc(DEVICE_DESCRIPTOR_LEN as u64) {
        Ok(r) => r,
        Err(_) => {
            reply_with_status(tx, req, E_IO);
            return;
        }
    };
    out.zero();
    match transfer(ctx, slot, &out) {
        Ok(n) => reply_descriptor(tx, req, &out, n.min(DEVICE_DESCRIPTOR_REPLY_LEN)),
        Err(e) => {
            recover_after(ctx, slot, DCI_EP0, e, Some(out));
            reply_with_status(tx, req, E_IO);
        }
    }
}
fn transfer(
    ctx: &mut Context,
    slot: u8,
    out: &crate::dma::DmaRegion,
) -> crate::error::XhciResult<usize> {
    let doorbell = ctx.driver.layout.doorbell_base;
    let intr = ctx.driver.layout.primary_intr_base;
    let max_slots = ctx.driver.layout.max_slots;
    let resources = ctx
        .driver
        .slots
        .resources_mut(slot, max_slots)
        .ok_or(crate::error::XhciError::ControllerUnsupported)?;
    get_device_descriptor(doorbell, intr, &mut ctx.driver.event_ring, slot, &mut resources.ep0, out)
}
/// The `n` bytes the device sent, as it sent them.
fn reply_descriptor(tx: &mut [u8], req: &Request, out: &crate::dma::DmaRegion, n: usize) {
    let payload_len = (STATUS_LEN + n) as u32;
    encode_response_header(tx, req, payload_len);
    write_status(&mut tx[RESP_HDR_LEN..], 0);
    let offset = RESP_HDR_LEN + STATUS_LEN;
    out.copy_to(&mut tx[offset..offset + n]);
    crate::server::reply::send(&tx[..RESP_HDR_LEN + payload_len as usize]);
}
