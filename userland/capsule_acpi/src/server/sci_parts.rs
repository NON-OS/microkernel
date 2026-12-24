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

//! The small parts of the SCI: whether it fired, a pressed power button acted
//! on, and what the report of one SCI says on the log (each GPE left off, why),
//! a GPE's cut runs and its arming again said once a minute (`sys::quota`).

use crate::boot::Acpi;
use crate::events_io::PortIo;
use crate::sys::clock::now_ms;
use crate::sys::log::Line;
use crate::sys::quota::{Kind, Quota};
use nonos_aml::events::{SciReport, PWRBTN};
use nonos_libc::{slice::into::irq_poll_into, IrqPollOut};

pub fn said(r: &SciReport, quota: &mut Quota) {
    for (n, off) in &r.disabled {
        let l = Line::new(b"GPE ").hex(u64::from(*n));
        use super::storm_words::{CUT, CUT_END, DISABLED_END, STORMED};
        match off {
            None => {
                l.str(b" left disabled: its method failed").end();
                Line::new(STORMED).hex(u64::from(*n)).str(DISABLED_END).end();
            }
            Some(ms) => {
                if let Some(h) = quota.say(Kind::GpeCut, u64::from(*n), now_ms()) {
                    l.str(b" off for ").dec(*ms).str(b" ms: its runs were cut").held(h).end();
                    let p = Line::new(STORMED).hex(u64::from(*n)).str(CUT);
                    p.dec(ms.div_ceil(1000)).str(CUT_END).end();
                }
            }
        }
    }
    for n in &r.stormed {
        let l = Line::new(b"GPE ").hex(u64::from(*n));
        l.str(b" turned off: it fired past the storm bound").end();
    }
}

/// Arms again each GPE whose back-off window has passed; a level source
/// still asserting is then served on the next SCI. And the power button left
/// to the kernel's poll, once the poll has taken a press.
pub fn rearm(acpi: &mut Acpi) {
    let Acpi { events, host, .. } = acpi;
    let Some(ev) = events.as_mut() else { return };
    let _ = ev.press_taken(&mut PortIo);
    match ev.rearm_due(&mut PortIo) {
        Ok(back) => back.iter().for_each(|n| {
            if let Some(h) = host.said.say(Kind::GpeArmed, u64::from(*n), now_ms()) {
                let l = Line::new(b"GPE ").hex(u64::from(*n));
                l.str(b" armed again after its window").held(h).end()
            }
        }),
        Err(_) => Line::new(b"SCI: event registers unreachable").end(),
    }
}

/// Whether the SCI fired since the last look.
pub fn fired(acpi: &mut Acpi) -> bool {
    let Some(sci) = acpi.sci.as_mut() else { return false };
    let mut out = IrqPollOut { seq: 0, overflow: 0 };
    if irq_poll_into(sci.grant, &mut out) < 0 || out.seq == sci.seq {
        return false;
    }
    sci.seq = out.seq;
    true
}

pub fn press(acpi: &mut Acpi, fixed: u16) {
    if fixed & PWRBTN != 0 {
        crate::power::off::press(&mut acpi.buttons.presses, now_ms());
    }
}

/// Each event the storm bound turned off, in plain words: the devices a
/// driver armed it to wake, by path, else the event alone.
pub fn say_stormed(acpi: &Acpi, stormed: &[u16]) {
    use super::storm_words::{STORMED, STORMED_END, WAKE, WAKE_END, WAKE_GPE};
    for &g in stormed {
        let armed = acpi.hidden.wake.rw.armed.iter().filter(|a| a.gpe == g);
        let mut any = false;
        for a in armed {
            any = true;
            let l = Line::new(WAKE).str(crate::boot::path(&acpi.aml, a.dev).as_bytes());
            l.str(WAKE_GPE).hex(u64::from(g)).str(WAKE_END).end();
        }
        if !any {
            Line::new(STORMED).hex(u64::from(g)).str(STORMED_END).end();
        }
    }
}
