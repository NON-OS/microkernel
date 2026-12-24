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

//! The start of the HID transport, as Asahi Linux runs it (AsahiLinux/linux at
//! 201be96, dockchannel-hid.c): each interface MTP announces (init) is
//! enabled once its announcement is whole, STM first and every other
//! only after STM says it is ready; a GPIO command is carried out and
//! acknowledged. Commands go out one at a time: those of the transport to
//! interface 0, each a feature report set, and those a driver sends an
//! interface of its own (`send`). The reply on the command channel must
//! come from that interface with the same sequence, flags and first byte,
//! and the sequence of the interface moves on after every command, answered
//! or timed out. Pure: the caller moves the bytes and keeps the clock.

use super::dchid_event::{Block, Event};
pub use super::dchid_start_types::*;

pub struct Start {
    pub ifaces: [Option<Iface>; 16],
    pub(super) queue: [Option<Cmd>; QUEUE],
    pub(super) queued: usize,
    /// The command sent and not yet answered.
    pub(super) outstanding: Option<Cmd>,
    /// The sequence of the next command, one for each interface.
    pub(super) seq: [u8; 16],
    pub(super) answer: Option<Answer>,
    stm_ready: bool,
    /// The caller can pulse the GPIO of an interface. Without it every GPIO
    /// command is refused: an acknowledgement says only what was done.
    pub gpio_pulse: bool,
}

impl Default for Start {
    fn default() -> Self {
        Start {
            ifaces: [None; 16],
            queue: [None; QUEUE],
            queued: 0,
            outstanding: None,
            seq: [0; 16],
            answer: None,
            stm_ready: false,
            gpio_pulse: false,
        }
    }
}

impl Start {
    /// One event from interface 0; what the caller must do now.
    pub fn event(&mut self, e: Event<'_>, raw: &[u8]) -> Result<Option<Action>, StartError> {
        match e {
            Event::Init { iface, name, more, blocks } => {
                let slot = &mut self.ifaces[usize::from(iface)];
                let f = slot.get_or_insert(Iface {
                    name: [0; 16],
                    name_len: 0,
                    phase: Phase::Announcing,
                    gpio: None,
                });
                if f.phase != Phase::Announcing {
                    return Ok(None);
                }
                f.name_len = name.len().min(16);
                f.name[..f.name_len].copy_from_slice(&name[..f.name_len]);
                for b in blocks {
                    if let (Block::GpioRequest { id, .. }, None) = (b, f.gpio) {
                        f.gpio = Some(id);
                    }
                }
                if more {
                    return Ok(None);
                }
                if self.stm_ready || name == b"stm" {
                    self.enable(iface)?;
                } else {
                    f.phase = Phase::Deferred;
                }
                Ok(None)
            }
            Event::Ready { iface } => {
                let Some(f) = self.ifaces[usize::from(iface)].as_mut() else { return Ok(None) };
                f.phase = Phase::Ready;
                if f.name() == b"stm" && !self.stm_ready {
                    self.stm_ready = true;
                    for i in 0..16u8 {
                        if self.ifaces[usize::from(i)].is_some_and(|f| f.phase == Phase::Deferred) {
                            self.enable(i)?;
                        }
                    }
                }
                Ok(None)
            }
            Event::Gpio { iface, gpio, cmd } => {
                let asked = self.ifaces[usize::from(iface)].and_then(|f| f.gpio);
                let pulse = (self.gpio_pulse && cmd == GPIO_PULSE)
                    .then_some(asked)
                    .flatten()
                    .filter(|&id| id == u16::from(gpio));
                let retcode = if pulse.is_some() { 0 } else { GPIO_REFUSED };
                let mut ack = [0u8; CMD_MAX];
                ack[0] = CMD_ACK_GPIO_CMD;
                ack[1..5].copy_from_slice(&retcode.to_le_bytes());
                let n = 5 + raw.len();
                ack.get_mut(5..n).ok_or(StartError::TooLong)?.copy_from_slice(raw);
                self.push(0, COMM_FLAGS, &ack[..n], Then::Nothing)?;
                Ok(pulse.map(|gpio| Action::PulseGpio { iface, gpio }))
            }
            Event::Other(_) => Ok(None),
        }
    }
}
