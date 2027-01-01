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
//! only after STM says it is ready; what MTP asks of the host is answered
//! (dchid_asks.rs). Commands go out one at a time: those of the transport to
//! interface 0, each a feature report set, and those a driver sends an
//! interface of its own (`send`). The reply on the command channel must
//! come from that interface with the same sequence, flags and first byte,
//! and the sequence of the interface moves on after every command, answered
//! or timed out. Pure: the caller moves the bytes and keeps the clock.

use super::dchid_event::{Block, Event};
use super::dchid_heard::Heard;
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
    pub(super) heard: Heard,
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
            heard: Heard::default(),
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
            Event::Gpio { iface, gpio, cmd } => self.line((iface, gpio, cmd), raw),
            Event::Call { iface, .. } => self.call(iface, raw),
            Event::Other(_) => Ok(None),
        }
    }
}
