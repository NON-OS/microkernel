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

//! What MTP asks of the host, and what it is answered. Facts of the full
//! forms: macOS 26.7.3 (25G342) on a MacBook Air M5, little-endian. None of
//! it is carried out by a name or a number MTP sends alone.
//!
//! 0xa0 works a line: the interface, its resource le16 at 2, the action
//! le32 at 4, a reason and a time, 20 bytes; actions 6 to 9 add a le32
//! length and so many bytes. Asahi Linux reads five bytes of it, the
//! resource and the action a byte each (dchid_event.rs), which is taken as
//! well. 0xb5 calls a function of the host: the interface at 2, its
//! name at 4, 12 bytes to give back, a le32 length at 24 and so many bytes.

use super::dchid_event::{iface, Event};
use super::dchid_start::{Action, Start};
use super::dchid_start_types::*;

/// Answers that may wait to go out; one more is dropped.
pub const ANSWERS: usize = 4;
const SHORT: usize = 5;
const WHOLE: usize = 20;
const CALL: usize = 28;
const CALL_ANSWER: usize = 40;

fn le32(d: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(d.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

/// `d` is `head` bytes, a le32 length, and as many bytes as that says.
fn ends_with_its_data(d: &[u8], head: usize) -> bool {
    le32(d, head).and_then(|n| (head + 4).checked_add(n as usize)) == Some(d.len())
}

pub(super) fn line(d: &[u8]) -> Option<Event<'_>> {
    let iface = iface(*d.get(1)?)?;
    match d.len() {
        SHORT => Some(Event::Gpio { iface, gpio: u16::from(d[2]), cmd: u32::from(d[4]) }),
        WHOLE.. => {
            Some(Event::Gpio { iface, gpio: u16::from_le_bytes([d[2], d[3]]), cmd: le32(d, 4)? })
        }
        _ => None,
    }
}

pub(super) fn call(d: &[u8]) -> Option<Event<'_>> {
    if !ends_with_its_data(d, CALL - 4) {
        return None;
    }
    Some(Event::Call { iface: iface(d[2])?, name: &d[4..12] })
}

impl Start {
    fn answer_mtp(&mut self, answer: &[u8]) -> Result<(), StartError> {
        let waiting = self.queue.iter().flatten().filter(|c| c.then == Then::Nothing).count();
        if waiting >= ANSWERS {
            return Err(StartError::Full);
        }
        self.push(0, COMM_FLAGS, answer, Then::Nothing)
    }

    /// The line `gpio` is to be worked as `cmd`, asked for by the bytes
    /// `raw`. In the full form only what macOS answers is answered: an
    /// interface and a resource it knows, and actions 3, 4, 5, 7 and 9.
    pub(super) fn line(
        &mut self,
        (iface, gpio, cmd): (u8, u16, u32),
        raw: &[u8],
    ) -> Result<Option<Action>, StartError> {
        let ours = self.ifaces[usize::from(iface)].and_then(|f| f.gpio) == Some(gpio);
        if raw.len() != SHORT {
            let whole = match cmd {
                6..=9 => ends_with_its_data(raw, WHOLE),
                _ => raw.len() == WHOLE,
            };
            if !whole {
                return Err(StartError::TooLong);
            }
            if !ours || !matches!(cmd, 3 | 4 | 5 | 7 | 9) {
                return Ok(None);
            }
        }
        let pulse = self.gpio_pulse && ours && cmd == u32::from(GPIO_PULSE);
        let retcode = if pulse { 0 } else { GPIO_REFUSED };
        let n = raw.len().min(WHOLE);
        let mut ack = [0u8; 5 + WHOLE];
        ack[0] = CMD_ACK_GPIO_CMD;
        ack[1..5].copy_from_slice(&retcode.to_le_bytes());
        ack[5..5 + n].copy_from_slice(&raw[..n]);
        self.answer_mtp(&ack[..5 + n])?;
        Ok(pulse.then_some(Action::PulseGpio { iface, gpio }))
    }

    /// The host has no function to call: every call is answered as failed.
    pub(super) fn call(&mut self, iface: u8, raw: &[u8]) -> Result<Option<Action>, StartError> {
        let mut answer = [0u8; CALL_ANSWER];
        answer[..3].copy_from_slice(&[CMD_CALL_ANSWER, 1, iface]);
        answer[4..24].copy_from_slice(raw.get(4..24).ok_or(StartError::TooLong)?);
        answer[24..28].copy_from_slice(&GPIO_REFUSED.to_le_bytes());
        self.answer_mtp(&answer)?;
        Ok(None)
    }
}
