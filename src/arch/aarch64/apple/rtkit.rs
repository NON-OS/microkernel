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

//! RTKit, the firmware the coprocessors of Apple run (ANS for the SSD, DCP, MTP,
//! SMC and the rest): the messages it exchanges with the application
//! processor over an ASC mailbox, read and written here as values. Pure, so
//! the every message of a coprocessor can be fuzzed on the host
//! (userland/apple_proofs); the mailbox and the driver above it move them.
//!
//! A message is 64 bits of payload and an endpoint, which the mailbox
//! carries in the low byte of a second 32-bit word; a second word of 0x100
//! or more is not a message. Endpoints below 0x20 are RTKit. The
//! the messages of management endpoint carry their type in bits 59:52. The
//! layout and the boot handshake (HELLO and its acknowledgement, the
//! endpoint map, starting endpoints, power states) are as m1n1 drives them
//! (AsahiLinux/m1n1, src/rtkit.c, at 5d915bad); this file is written from
//! that description, not from its code.

/// The endpoints of RTKit.
pub mod ep {
    pub const MGMT: u8 = 0;
    pub const CRASHLOG: u8 = 1;
    pub const SYSLOG: u8 = 2;
    pub const DEBUG: u8 = 3;
    pub const IOREPORT: u8 = 4;
    pub const OSLOG: u8 = 8;
    /// Endpoints from here on are the coprocessor application.
    pub const APP_FIRST: u8 = 0x20;
}

/// The RTKit versions this side speaks; HELLO offers a range.
pub const VERSION_MIN: u16 = 11;
pub const VERSION_MAX: u16 = 12;

/// Power states, in the low 16 bits of the power messages.
pub mod power {
    pub const OFF: u16 = 0x00;
    pub const SLEEP: u16 = 0x01;
    pub const IDLE: u16 = 0x201;
    pub const QUIESCED: u16 = 0x10;
    pub const ON: u16 = 0x20;
    /// Asked of the coprocessor to start it.
    pub const INIT: u16 = 0x220;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Message {
    pub endpoint: u8,
    pub payload: u64,
}

/// The message in the two words of a mailbox, or None for a second word that
/// names no endpoint.
pub fn from_words(payload: u64, second: u32) -> Option<Message> {
    u8::try_from(second).ok().map(|endpoint| Message { endpoint, payload })
}

pub fn to_words(m: Message) -> (u64, u32) {
    (m.payload, u32::from(m.endpoint))
}

const fn field(v: u64, hi: u32, lo: u32) -> u64 {
    (v >> lo) & ((1u64 << (hi - lo + 1)) - 1)
}

const fn put(v: u64, hi: u32, lo: u32) -> u64 {
    (v & ((1u64 << (hi - lo + 1)) - 1)) << lo
}

/// A message on the management endpoint, as the coprocessor sends it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mgmt {
    Hello {
        min: u16,
        max: u16,
    },
    /// A page of the endpoint map: endpoints `32 * base + i` for each set
    /// bit `i`; `last` on the final page.
    EpMap {
        base: u8,
        bitmap: u32,
        last: bool,
    },
    IopPower(u16),
    ApPower(u16),
    Other(u8),
}

pub fn mgmt(payload: u64) -> Mgmt {
    let state = field(payload, 15, 0) as u16;
    match field(payload, 59, 52) as u8 {
        1 => Mgmt::Hello { min: state, max: field(payload, 31, 16) as u16 },
        7 => Mgmt::IopPower(state),
        8 => Mgmt::EpMap {
            base: field(payload, 34, 32) as u8,
            bitmap: field(payload, 31, 0) as u32,
            last: payload & (1 << 51) != 0,
        },
        0xb => Mgmt::ApPower(state),
        t => Mgmt::Other(t),
    }
}

/// The version to answer HELLO with: the highest both sides speak.
pub fn negotiate(min: u16, max: u16) -> Option<u16> {
    let v = max.min(VERSION_MAX);
    (min <= max && v >= min.max(VERSION_MIN)).then_some(v)
}

const fn mgmt_type(t: u64) -> u64 {
    put(t, 59, 52)
}

pub fn hello_ack(version: u16) -> Message {
    let v = u64::from(version);
    let payload = mgmt_type(2) | put(v, 15, 0) | put(v, 31, 16);
    Message { endpoint: ep::MGMT, payload }
}

/// The answer to one page of the endpoint map; `more` asks for the next.
pub fn epmap_reply(base: u8, last: bool) -> Message {
    let tail = if last { 1 << 51 } else { 1 };
    let payload = mgmt_type(8) | put(u64::from(base), 34, 32) | tail;
    Message { endpoint: ep::MGMT, payload }
}

pub fn start_endpoint(endpoint: u8) -> Message {
    let payload = mgmt_type(5) | put(u64::from(endpoint), 39, 32) | (1 << 1);
    Message { endpoint: ep::MGMT, payload }
}

pub fn iop_power(state: u16) -> Message {
    Message { endpoint: ep::MGMT, payload: mgmt_type(6) | put(u64::from(state), 15, 0) }
}

pub fn ap_power(state: u16) -> Message {
    Message { endpoint: ep::MGMT, payload: mgmt_type(0xb) | put(u64::from(state), 15, 0) }
}
