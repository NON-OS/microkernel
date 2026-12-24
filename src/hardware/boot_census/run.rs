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

//! The census looked at on the tick of the init, once a second, and said when
//! `when::say_now` says so.

use super::cpu_line::cpu_line;
use super::plain::{no_device_table, plain, thermal_now, ALL_UP, NOT_UP};
use super::rule::{census, Census, Class, Tally};
use super::rule_render::{render, render_summary};
use super::rule_words::reasons;
use super::when::{say_now, Look};
use crate::arch::acpi_dsdt_read as dsdt_read;
use crate::sys::serial::Line;
use spin::Mutex;

/// A census and the reason of each row as printed: the census holds codes, and a
/// change in the text of the device table is a change to say.
type Said = (Census, [Option<&'static str>; 11]);

struct State {
    from: Option<u64>,
    said: Option<Said>,
}

static STATE: Mutex<State> = Mutex::new(State { from: None, said: None });

/// Init has spawned everything: the census may be taken from now.
pub fn start(now_ms: u64) {
    STATE.lock().from.get_or_insert(now_ms);
}

pub fn tick(now_ms: u64) {
    let mut s = STATE.lock();
    let Some(from) = s.from else { return };
    let facts = super::gather::facts(now_ms);
    let c = census(&facts);
    let now = (c, reasons(&facts, &c));
    let look = Look {
        said: s.said.is_some(),
        changed: s.said.as_ref() != Some(&now),
        green: Tally::of(&c.rows).green(),
        pass_done: crate::hardware::broker::acpi::first_pass::done() || !facts.acpi_capsule,
        waited_ms: now_ms.saturating_sub(from),
    };
    if say_now(look) {
        say(&now, now_ms.saturating_sub(from));
        s.said = Some(now);
    }
}

/// The census last said, as its lines (`MkBootCensus`); empty before it is.
pub fn text() -> alloc::vec::Vec<u8> {
    let mut v = alloc::vec::Vec::new();
    let Some((c, why)) = STATE.lock().said else { return v };
    for (r, why) in c.rows.iter().zip(why) {
        render(r, why, &mut |b| v.extend_from_slice(b));
        v.push(b'\n');
    }
    let (listed, planned, online) = cpus();
    cpu_line(listed, planned, online, &mut |b| v.extend_from_slice(b));
    v.push(b'\n');
    render_summary(&Tally::of(&c.rows), &mut |b| v.extend_from_slice(b));
    v.push(b'\n');
    v
}

fn say((c, why): &Said, after_ms: u64) {
    Line::new().str(b"[CENSUS] taken ").dec(after_ms).str(b" ms after init's spawns").end();
    for ((r, why), code) in c.rows.iter().zip(*why).zip(c.why) {
        let mut l = Line::new();
        render(r, why, &mut |b| {
            l.str(b);
        });
        l.end();
        if let Some(words) = plain(r, code) {
            Line::new().str(b"[DEVICES] ").str(words.as_bytes()).end();
        }
        if let Some(words) = (r.class == Class::Thermal).then(zone_heat).and_then(thermal_now) {
            Line::new().str(b"[DEVICES] ").str(words.as_bytes()).end();
        }
        let tables = crate::arch::acpi_declared().is_some();
        let unread = (r.class == Class::Thermal).then(|| no_device_table(tables, dsdt_read()));
        if let Some(words) = unread.flatten() {
            Line::new().str(b"[DEVICES] ").str(words.as_bytes()).end();
        }
    }
    let (listed, planned, online) = cpus();
    let mut l = Line::new();
    cpu_line(listed, planned, online, &mut |b| {
        l.str(b);
    });
    l.end();
    let tally = Tally::of(&c.rows);
    let mut l = Line::new();
    render_summary(&tally, &mut |b| {
        l.str(b);
    });
    l.end();
    let mut l = Line::new();
    l.str(b"[DEVICES] ");
    match tally.missing {
        0 => l.str(ALL_UP.as_bytes()),
        n => l.dec(u64::from(n)).str(NOT_UP.as_bytes()),
    };
    l.end();
}

/// Whether the firmware lists its processors, the CPUs the kernel set out to
/// run and those running. Only the MADT lists them on x86; elsewhere the
/// device tree always does.
fn cpus() -> (bool, usize, usize) {
    #[cfg(target_arch = "x86_64")]
    let listed = !crate::arch::x86_64::acpi::processors().is_empty();
    #[cfg(not(target_arch = "x86_64"))]
    let listed = true;
    (listed, crate::smp::cpu_count(), crate::smp::cpus_online())
}

crate::arch::acpi_only! {
    /// Whether the last thermal word says a zone is hot, and critical.
    fn zone_heat() -> Option<(bool, bool)> {
        use crate::hardware::broker::acpi::platform_event::{CRITICAL, HOT};
        let now = crate::sys::clock::since_boot_ms();
        let w = crate::hardware::broker::acpi::thermal_watch::latest(now)?;
        Some((w & HOT != 0, w & CRITICAL != 0))
    }
}

crate::arch::acpi_only! { else
    /// No ACPI service to send a thermal word: no zone is said hot.
    fn zone_heat() -> Option<(bool, bool)> {
        None
    }
}
