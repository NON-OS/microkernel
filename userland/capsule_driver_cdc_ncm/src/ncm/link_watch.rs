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

//! The link as the device reports it: its notification endpoint looked
//! at now and then, NETWORK_CONNECTION kept. The stack takes frames only
//! from the card it uses and asks any other for its link alone, so the
//! looks come from the receive path and, without receives, from the frame
//! service on its clock (Nic::look); there a device that is gone is found too.

use nonos_usbnet::Bus;

use super::link::Ncm;
use super::notice::connected;

/// The notification endpoint looked at once every LOOK_EVERY receives: the
/// link changes seldom, and each look is one call to the host.
const LOOK_EVERY: u32 = 64;
/// And once every IDLE_EVERY requests with no receive among them.
const IDLE_EVERY: u32 = 8;

pub(super) fn look_at_link<B: Bus>(ncm: &mut Ncm<B>) {
    ncm.idle = 0;
    ncm.looks = ncm.looks.wrapping_add(1);
    if let Some(dci) = ncm.notify.filter(|_| ncm.looks.is_multiple_of(LOOK_EVERY)) {
        let _ = look(ncm, dci);
    }
}

pub(super) fn watch<B: Bus>(ncm: &mut Ncm<B>) -> Option<Result<(), i32>> {
    ncm.idle = ncm.idle.wrapping_add(1);
    if !ncm.idle.is_multiple_of(IDLE_EVERY) {
        return None;
    }
    let came = ncm.notify.and_then(|dci| look(ncm, dci).ok());
    ncm.present.after(&mut ncm.bus, came)
}

/// Whether a notification came.
fn look<B: Bus>(ncm: &mut Ncm<B>, dci: u8) -> Result<bool, i32> {
    let mut n = [0u8; 16];
    let Some(len) = ncm.bus.interrupt_in_poll(dci, &mut n)? else { return Ok(false) };
    ncm.link = connected(&n[..len]).unwrap_or(ncm.link);
    Ok(true)
}
