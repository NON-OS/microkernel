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

//! MTP running (docs/apple/input.md): each poll serves its RTKit session
//! (syslog acknowledgements, I/O report echoes) and runs its HID transport,
//! and every interface descriptor and report goes into RELAY, the bounded
//! channel the HID capsule reads; nothing here decodes HID. Polled, never
//! from interrupt context, so a plain lock is enough. RELAY is made when
//! MTP comes up and is that of the only producer. After the transport the
//! trackpad takes its step (dchid_pad.rs); its surface, once asked for, goes
//! into RELAY too.

use spin::Mutex;

use super::super::dchid_pad::{Pad, Told};
use super::super::dchid_pump::Pump;
use super::super::dchid_start::Start;
use super::super::hid_relay::{Relay, KIND_FEATURE};
use super::super::mtp_hold::Hold;
use super::super::mtp_state::{Off, Reached};
use super::super::mtp_why::transport;
use super::super::rtkit_session::Event;
use super::driver::Mtp;
use super::heard;
use super::pad;
use super::state;
use crate::sys::boot_log;

/// The channel the HID capsule reads the HID bytes of MTP from; None until MTP
/// is up.
pub static RELAY: Mutex<Option<Relay>> = Mutex::new(None);

/// MTP is up and no process has read from it.
pub fn unread() -> bool {
    RELAY.lock().as_ref().is_some_and(|r| !r.was_read())
}

/// MTP and the HID transport over it.
pub struct Running {
    pub mtp: Mtp,
    pub hid: Start,
    pub pump: Pump,
    pad: Pad,
}

impl Running {
    pub fn new(mtp: Mtp) -> Self {
        *RELAY.lock() = Some(Relay::default());
        Running { mtp, hid: Start::default(), pump: Pump::default(), pad: Pad::default() }
    }

    /// An error is final: the caller takes MTP down (`stop`). At monotonic
    /// time `now`, at most `rounds` RTKit messages served and
    /// `rounds` packets taken; less when none is left.
    pub fn poll(&mut self, now: u64, rounds: usize) -> Result<(), Off> {
        for _ in 0..rounds {
            match self.mtp.session.poll(&mut self.mtp.memory)? {
                Event::Idle => break,
                Event::App(_) | Event::Handled | Event::Syslog { .. } | Event::Dropped => {}
            }
        }
        let mut relay = RELAY.lock();
        let mut push = |kind: u8, iface: u8, bytes: &[u8]| {
            relay.as_mut().is_some_and(|r| r.push(kind, iface, bytes))
        };
        for _ in 0..rounds {
            let report = |kind: u8, iface: u8, bytes: &[u8]| {
                push(kind, iface, bytes);
            };
            let r = self.pump.step(&self.mtp.channel, &mut self.hid, now, report, heard::say);
            if !r.map_err(|_| Off::Transport)? {
                break;
            }
        }
        let memory = &mut self.mtp.memory.held.memory;
        match self.pad.step(&mut self.hid, now, |iface| pad::load(memory, iface)) {
            Told::Nothing => {}
            Told::Surface { iface, answer } => {
                let kept = push(KIND_FEATURE, iface, answer.bytes());
                match kept {
                    true => boot_log::ok("MTP", pad::UP),
                    false => boot_log::warn(pad::LOST),
                }
            }
            Told::Off(off) => boot_log::warn(pad::why(off)),
        }
        Ok(())
    }

    pub fn reached(&self) -> Reached {
        transport(&self.hid, &self.pump)
    }

    /// Take MTP down: its CPU halted, its runs unmapped, then freed, then its domain
    /// dropped, and the relay closed.
    pub fn stop(mut self) -> usize {
        *RELAY.lock() = None;
        let kept = self.mtp.memory.release();
        let (found, left) = self.mtp.memory.held.cpu.found_and_left();
        state::say_cpu(found, left);
        drop(self.mtp);
        kept
    }
}
