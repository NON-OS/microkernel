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

//! Where a whole packet of the HID transport of MTP goes (dchid_pump.rs): a
//! reply to the command of the start, an event to the start, with an
//! the HID descriptor of the interface handed up as it comes, and a device report
//! to the caller.

use super::dchid_event::{inbound, Block, Event, Inbound};
use super::dchid_frame::{decode, sub_header, CHANNEL_CMD};
use super::dchid_start::{Action, Start, StartError};
use super::hid_relay::{KIND_DESCRIPTOR, KIND_REPORT};

/// False when the packet is refused: a header out of form or a wrong sum.
/// No event is an error, as that would end the transport and the keyboard:
/// one that cannot be taken or answered is counted and dropped.
pub(super) fn route(
    packet: &[u8],
    start: &mut Start,
    mut report: impl FnMut(u8, u8, &[u8]),
    mut action: impl FnMut(Action),
) -> Result<bool, StartError> {
    let Ok(p) = decode(packet) else { return Ok(false) };
    if p.channel == CHANNEL_CMD {
        start.reply(p);
        return Ok(true);
    }
    match inbound(p) {
        Some(Inbound::Event(e)) => {
            if let Event::Init { iface, blocks, .. } = e {
                for b in blocks {
                    if let Block::Descriptor(d) = b {
                        report(KIND_DESCRIPTOR, iface, d);
                    }
                }
            }
            let raw = sub_header(p.body).map_or(&[][..], |s| s.1);
            let taken = start.event(e, raw);
            start.heard.event(raw, taken.is_err()).into_iter().for_each(|n| action(Action::Say(n)));
            if let Ok(Some(a)) = taken {
                action(a);
            }
        }
        Some(Inbound::Report { iface, data }) => report(KIND_REPORT, iface, data),
        None => {
            let event = sub_header(p.body).filter(|s| p.iface == 0 && s.0 >> 6 == 0);
            let note = event.and_then(|(_, raw, _)| start.heard.event(raw, true));
            note.into_iter().for_each(|n| action(Action::Say(n)));
        }
    }
    Ok(true)
}
