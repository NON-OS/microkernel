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

//! The device's unasked messages: its notification endpoint looked at once
//! every LOOK_EVERY receives, or every IDLE_EVERY requests with no receive
//! among them (Nic::look), as of a card the stack does not use, whose
//! going is found there too, and when it says a response waits, that
//! response read once and acted on: a media state kept, a KEEPALIVE
//! answered. Without the endpoint the link reads up while bound.

use nonos_usbnet::xhci::CONTROL_MAX;
use nonos_usbnet::{Bus, Setup};

use super::from_device::{from_device, keepalive_done, FromDevice};
use super::link::Rndis;
use super::message::{GET_ENCAPSULATED_RESPONSE, SEND_ENCAPSULATED_COMMAND};

const LOOK_EVERY: u32 = 64;
const IDLE_EVERY: u32 = 8;

pub(super) fn look_at_link<B: Bus>(nic: &mut Rndis<B>) {
    nic.idle = 0;
    nic.looks = nic.looks.wrapping_add(1);
    if let Some(dci) = nic.notify.filter(|_| nic.looks.is_multiple_of(LOOK_EVERY)) {
        let _ = look(nic, dci);
    }
}

pub(super) fn watch<B: Bus>(nic: &mut Rndis<B>) -> Option<Result<(), i32>> {
    nic.idle = nic.idle.wrapping_add(1);
    if !nic.idle.is_multiple_of(IDLE_EVERY) {
        return None;
    }
    let came = nic.notify.and_then(|dci| look(nic, dci).ok());
    nic.present.after(&mut nic.bus, came)
}

/// Whether a notification came and its response was read.
fn look<B: Bus>(nic: &mut Rndis<B>, dci: u8) -> Result<bool, i32> {
    if nic.bus.interrupt_in_poll(dci, &mut [0u8; 16])?.is_none() {
        return Ok(false);
    }
    let mut r = [0u8; CONTROL_MAX];
    let get = Setup::class(true, GET_ENCAPSULATED_RESPONSE, 0, nic.comm);
    let len = nic.bus.control_in(get, &mut r)?;
    match from_device(&r[..len.min(CONTROL_MAX)]) {
        FromDevice::Media(up) => nic.link = up,
        FromDevice::KeepAlive(id) => {
            let send = Setup::class(false, SEND_ENCAPSULATED_COMMAND, 0, nic.comm);
            let _ = nic.bus.control_out(send, &keepalive_done(id));
        }
        FromDevice::Other => {}
    }
    Ok(true)
}
