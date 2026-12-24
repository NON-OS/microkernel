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

//! The EC's event (ACPI 6.5, 12.6): its queries drained (`nonos_aml::ec::
//! drain`, at most 32 a call), then each _Qxx run. An EC that floods past
//! the storm bound, or has stalled, is turned off with one line, then the
//! same in plain words: its space is refused and the SCI path quiets its GPE.
//! A query with no method, or whose method faults, is said once a minute
//! (`sys::quota`), however fast the EC raises it. A pass that met more
//! events than it reads leaves `ec_more` set, and the loop drains again
//! (`server::sci::catch_up`); that too is said once a minute.

use super::off_words::{off_words, BEHIND, FAULTED, NO_METHOD, TIMED_OUT};
use super::state::Ec;
use crate::boot::evaluate;
use crate::events_io::PortIo;
use crate::host::CapsuleHost;
use crate::sys::clock::now_ms;
use crate::sys::log::Line;
use crate::sys::quota::Kind;
use alloc::vec::Vec;
use nonos_aml::ec::{drain, EcError, Health, Off};
use nonos_aml::exec::{Fault, FaultKind};
use nonos_aml::load::Aml;

pub fn serve(ec: &Ec, aml: &mut Aml, host: &mut CapsuleHost) -> Result<(), Fault> {
    if !host.ec_health.usable() {
        return Ok(());
    }
    let r = drain(&ec.ports, &mut PortIo, &mut host.ec_floods);
    if matches!(r, Err(EcError::Timeout)) {
        say_timeout();
    }
    if host.ec_health.note(&r) {
        say_off(&host.ec_health);
    }
    if let Some(l) = crate::trace::line() {
        let l = l.str(b"ec drain ");
        match &r {
            Ok(d) => l
                .str(b"queries=")
                .dec(d.queries.len() as u64)
                .str(b" flooded=")
                .dec(u64::from(d.flooded))
                .end(),
            Err(_) => l.str(b"failed strikes=").dec(u64::from(host.ec_health.strikes())).end(),
        }
    }
    host.ec_more = r.as_ref().is_ok_and(|d| d.more);
    let d = r.map_err(|_| Fault::new(FaultKind::Region, 0, 0))?;
    if d.more {
        if let Some(h) = host.said.say(Kind::EcBehind, 0, now_ms()) {
            Line::new(BEHIND).held(h).end();
        }
    }
    if d.flooded && host.ec_health.flooded() {
        say_off(&host.ec_health);
    }
    for q in d.queries {
        match ec.queries.get(&q) {
            Some(&m) => {
                if let Err(f) = evaluate(aml, host, m, Vec::new()) {
                    if let Some(h) = host.said.say(Kind::EcFaulted, q as u64, now_ms()) {
                        let l = Line::new(b"EC _Q").hex(q as u64).str(b" faulted at ");
                        l.hex(f.at as u64).held(h).end();
                        Line::new(FAULTED.0).hex(q as u64).str(FAULTED.1).end();
                    }
                }
            }
            None => {
                if let Some(h) = host.said.say(Kind::EcNoMethod, q as u64, now_ms()) {
                    Line::new(b"EC query ").hex(q as u64).str(b" has no method").held(h).end();
                    Line::new(NO_METHOD.0).hex(q as u64).str(NO_METHOD.1).end();
                }
            }
        }
    }
    Ok(())
}

/// The counted line the tools read, then the same in plain words.
pub fn say_off(h: &Health) {
    let why: &[u8] = match h.off {
        Some(Off::Stalled) => b"three waits in a row timed out",
        Some(Off::Flooded) => b"it raised more events than the storm bound allows",
        Some(Off::Spent) => b"its waits this boot reached their budget; off until the next boot",
        None => return,
    };
    Line::new(b"EC turned off: ").str(why).str(b"; its space is refused, its GPE quieted").end();
    if let Some(plain) = off_words(h) {
        Line::new(plain).end();
    }
}

/// A transaction the EC did not answer in time, in plain words. The EC's
/// budget of timeouts in a boot (`BUDGET`) bounds how often it is said.
pub fn say_timeout() {
    Line::new(TIMED_OUT).end();
}
