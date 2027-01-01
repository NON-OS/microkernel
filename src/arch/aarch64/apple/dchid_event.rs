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

//! What the HID transport of MTP says once a packet is whole (dchid_frame.rs),
//! as Asahi Linux reads it (AsahiLinux/linux at 201be96,
//! drivers/hid/dockchannel-hid/dockchannel-hid.c). On the report channel,
//! a sub-header whose flags' top two bits are 0 carries an input report:
//! from interface 0 an event about the transport itself, from any other a
//! report of the device of that interface. Events announce an interface (init,
//! with blocks: its HID descriptor, a GPIO it needs, its product name), say
//! it is ready, or ask for a GPIO to be driven.
//!
//! Every length and index is checked before it is used; an interface past
//! 15, a block longer than what is left, or a field cut short is refused.

use super::dchid_asks;
pub use super::dchid_event_blocks::{Block, Blocks};
use super::dchid_frame::{sub_header, Packet, CHANNEL_REPORT, IFACES};

pub const EVENT_GPIO_CMD: u8 = 0xa0;
/// A function of the host called (dchid_asks.rs).
pub const EVENT_CALL: u8 = 0xb5;
pub const EVENT_INIT: u8 = 0xf0;
pub const EVENT_READY: u8 = 0xf1;
/// type, two bytes, interface, a 16-byte name, more packets, a pad byte.
const INIT_HDR: usize = 22;
const NAME: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inbound<'a> {
    Event(Event<'a>),
    Report { iface: u8, data: &'a [u8] },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event<'a> {
    Init { iface: u8, name: &'a [u8], more: bool, blocks: Blocks<'a> },
    Ready { iface: u8 },
    Gpio { iface: u8, gpio: u16, cmd: u32 },
    Call { iface: u8, name: &'a [u8] },
    Other(u8),
}

/// The bytes up to the first NUL.
pub(super) fn cstr(b: &[u8]) -> &[u8] {
    &b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())]
}

/// An input report carried by `p`, or None for anything else on the report
/// channel, the command channel, or a sub-header longer than its body.
pub fn inbound(p: Packet<'_>) -> Option<Inbound<'_>> {
    if p.channel != CHANNEL_REPORT {
        return None;
    }
    let (flags, data, _) = sub_header(p.body)?;
    if flags >> 6 != 0 {
        return None;
    }
    if p.iface != 0 {
        return Some(Inbound::Report { iface: p.iface, data });
    }
    event(data).map(Inbound::Event)
}

pub(super) fn iface(i: u8) -> Option<u8> {
    (i < IFACES).then_some(i)
}

pub fn event(d: &[u8]) -> Option<Event<'_>> {
    Some(match *d.first()? {
        EVENT_INIT => {
            let h = d.get(..INIT_HDR)?;
            let name = cstr(&h[4..4 + NAME]);
            Event::Init {
                iface: iface(h[3])?,
                name,
                more: h[20] != 0,
                blocks: Blocks(&d[INIT_HDR..]),
            }
        }
        EVENT_READY => Event::Ready { iface: iface(*d.get(1)?)? },
        EVENT_GPIO_CMD => dchid_asks::line(d)?,
        EVENT_CALL => dchid_asks::call(d)?,
        t => Event::Other(t),
    })
}
