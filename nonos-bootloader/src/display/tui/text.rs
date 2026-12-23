// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The screens as plain lines for the serial console, so a machine with no
//! display, or one watched over a serial cable, shows the same menu, the
//! same checks and the same refusal. Lines are Latin-1 like every loader
//! string, at most WIDTH columns, wrapped at spaces; the sink turns them
//! into bytes for the wire. Only what the model holds is written.

use alloc::vec::Vec;

use super::model::{Check, EntryKind, Machine, Menu, Outcome, Refusal, Release, State, Verify};
use super::setup::{Cursor, Kind, Source};
use super::widget::{dec, stamp};

/// The widest line written: an 80 column terminal shows it whole after
/// its prompt, and a 100 column one with room.
pub const WIDTH: usize = 96;

/// The sign a byte of a loader string stands for. Latin-1 is its own code
/// point; the others are the signs the fonts of the screens keep at a byte
/// (assets/fonts/make_outlines.py).
pub fn code_point(b: u8) -> u16 {
    match b {
        0x02 => 0xD7,
        0x10 => 0x2192,
        0x11 => 0x2190,
        0x18 => 0x2191,
        0x19 => 0x2193,
        0x85 => 0x2026,
        0x8B => 0x2039,
        0x9B => 0x203A,
        0xB3 => 0x2265,
        _ => b as u16,
    }
}

/// Where lines go.
pub trait Sink {
    fn line(&mut self, s: &[u8]);
}

/// A line being built.
struct Line(Vec<u8>);

impl Line {
    fn new() -> Line {
        Line(Vec::with_capacity(WIDTH))
    }

    fn push(&mut self, s: &[u8]) -> &mut Line {
        self.0.extend_from_slice(s);
        self
    }

    fn num(&mut self, n: u64) -> &mut Line {
        self.push(dec(n).as_bytes())
    }

    fn pad(&mut self, to: usize) -> &mut Line {
        while self.0.len() < to {
            self.0.push(b' ');
        }
        self
    }

    fn emit(&self, out: &mut impl Sink) {
        let end = self.0.iter().rposition(|&b| b != b' ').map_or(0, |i| i + 1);
        out.line(&self.0[..end]);
    }
}

fn heading(out: &mut impl Sink, r: Option<&Release<'_>>, what: &[u8]) {
    let mut l = Line::new();
    l.push(b"== ");
    if let Some(r) = r {
        l.push(b"N\xD8NOS ").push(r.version).push(b" ").push(r.channel).push(b" \xB7 ");
    }
    l.push(what).push(b" ==");
    l.emit(out);
}

/// `text` after `lead`, wrapped at spaces, later lines indented to `indent`.
pub fn wrapped(out: &mut impl Sink, lead: &[u8], indent: usize, text: &[u8]) {
    let mut l = Line::new();
    l.push(lead);
    let mut rest = text;
    loop {
        while rest.first() == Some(&b' ') {
            rest = &rest[1..];
        }
        let room = WIDTH.saturating_sub(l.0.len()).max(1);
        if rest.len() <= room {
            l.push(rest).emit(out);
            return;
        }
        let cut = rest[..=room].iter().rposition(|&b| b == b' ').filter(|&c| c > 0).unwrap_or(room);
        l.push(&rest[..cut]).emit(out);
        rest = &rest[cut..];
        l = Line::new();
        l.pad(indent);
    }
}

/// Facts joined with a middle dot, a new line when the next would not fit.
fn facts(out: &mut impl Sink, lead: &[u8], items: &[(&[u8], &[u8])]) {
    let mut l = Line::new();
    l.push(lead);
    let mut first = true;
    for (k, v) in items {
        let len = k.len() + 1 + v.len() + if first { 0 } else { 3 };
        if !first && l.0.len() + len > WIDTH {
            l.emit(out);
            l = Line::new();
            l.pad(lead.len());
            first = true;
        }
        if !first {
            l.push(b" \xB7 ");
        }
        l.push(k).push(b" ").push(v);
        first = false;
    }
    if !items.is_empty() {
        l.emit(out);
    }
}

fn yes(b: bool, on: &'static [u8], off: &'static [u8]) -> &'static [u8] {
    if b {
        on
    } else {
        off
    }
}

/// The machine facts the model holds, in plain words.
pub fn machine(out: &mut impl Sink, m: &Machine<'_>) {
    let keys = m.release_keys.map(|n| dec(n as u64));
    let mut mode = Line::new();
    if let Some((w, h)) = m.display {
        mode.num(w as u64).push(b"x").num(h as u64);
    }
    let all: [(&[u8], Option<&[u8]>); 12] = [
        (b"secure boot", m.secure_boot.map(|b| yes(b, b"on", b"off"))),
        (b"platform key", m.platform_key.map(|b| yes(b, b"present", b"absent"))),
        (b"signature db", m.signature_db.map(|b| yes(b, b"valid", b"not valid"))),
        (b"tpm 2.0", m.tpm.map(|b| yes(b, b"measuring", b"not found"))),
        (b"rollback", m.rollback_counter.map(|b| yes(b, b"tpm counter", b"no counter"))),
        (b"hardware rng", m.hardware_rng.map(|b| yes(b, b"yes", b"no"))),
        (b"release keys", keys.as_ref().map(|d| d.as_bytes())),
        (b"crypto self-test", m.self_test.map(|b| yes(b, b"passed", b"failed"))),
        (b"umip", m.umip.map(|b| yes(b, b"yes", b"no"))),
        (b"build floor", m.build_floor),
        (b"starting from", m.boot_from),
        (b"display", m.display.map(|_| &mode.0[..])),
    ];
    let items: Vec<(&[u8], &[u8])> = all.iter().filter_map(|&(k, v)| Some((k, v?))).collect();
    facts(out, b"machine  ", &items);
}

/// The boot menu.
pub fn menu(out: &mut impl Sink, m: &Menu<'_>) {
    heading(out, Some(&m.release), b"boot menu");
    for (i, e) in m.entries.iter().enumerate() {
        let mut l = Line::new();
        l.push(if i == m.sel { b" > " } else { b"   " }).num(i as u64 + 1).pad(7);
        l.push(e.label).pad(28);
        match (e.kind, e.ready()) {
            (EntryKind::Toggle { on }, _) => {
                l.push(yes(on, b"on", b"off"));
            }
            (_, Some(true)) => {
                l.push(b"ready");
            }
            (_, Some(false)) => {
                l.push(b"refused here: ");
                for (j, n) in e.missing().enumerate() {
                    l.push(if j > 0 { b", " } else { b"" }).push(n);
                }
            }
            (_, None) => {}
        }
        if i == m.default && e.kind == EntryKind::Boot {
            l.pad(60).push(b"default");
        }
        l.emit(out);
    }
    if let Some(e) = m.selected() {
        wrapped(out, b"    ", 4, e.about);
        if m.detail {
            if !e.spec.is_empty() {
                wrapped(out, b"    checks  ", 12, e.spec);
            }
            if let Some(p) = e.policy {
                wrapped(out, b"    policy  ", 12, p);
            }
            for n in e.needs {
                let mut l = Line::new();
                l.pad(12).push(if n.met { b"[met]     " } else { b"[missing] " }).push(n.name);
                l.emit(out);
            }
            if e.ready() == Some(false) {
                wrapped(out, b"    ", 4, b"The loader refuses this entry before the kernel runs and names what is missing.");
            }
        }
    }
    machine(out, &m.machine);
    let mut l = Line::new();
    match (m.remaining_s, m.default_entry()) {
        (0, _) | (_, None) => {
            l.push(b"timer held");
        }
        (s, Some(e)) => {
            l.push(e.label).push(b" in ").num(s as u64).push(b" s \xB7 any key holds the timer");
        }
    }
    l.emit(out);
    let mut l = Line::new();
    l.push(b"keys  up/down select \xB7 enter start \xB7 1-");
    l.num(m.entries.len().min(9) as u64).push(b" jump \xB7 k kernel setup \xB7 tab detail");
    l.emit(out);
}

fn state_word(s: State) -> &'static [u8] {
    match s {
        State::Pending => b"pending",
        State::Running => b"running",
        State::Unchecked => b"not checked",
        State::Passed => b"passed",
        State::Refused => b"REFUSED",
    }
}

/// One check, as it settles.
pub fn check(out: &mut impl Sink, c: &Check<'_>) {
    let mut l = Line::new();
    match c.at_ms {
        Some(t) => l.push(&stamp(t)),
        None => l.push(b"           "),
    };
    l.push(b" ").push(c.label).pad(24).push(state_word(c.state)).pad(37);
    if let Some(ms) = c.ms {
        l.num(ms as u64).push(b" ms");
    }
    l.pad(46);
    if matches!(c.state, State::Passed | State::Unchecked) {
        l.push(c.value);
    }
    l.emit(out);
}

fn checks(out: &mut impl Sink, v: &Verify<'_>) {
    for c in v.checks {
        check(out, c);
    }
    summary(out, v);
}

/// The line under the checks: how many passed, and the time to the verdict.
pub fn summary(out: &mut impl Sink, v: &Verify<'_>) {
    let mut l = Line::new();
    match v.outcome {
        Outcome::Running => l.push(b"checking \xB7 ").num(v.passed() as u64).push(b" of "),
        /* A check left out is a check not passed, and no word hides it. */
        Outcome::Verified if v.passed() < v.checks.len() => {
            l.push(b"checked \xB7 ").num(v.passed() as u64).push(b" of ")
        }
        Outcome::Verified => l.push(b"verified \xB7 ").num(v.passed() as u64).push(b" of "),
        Outcome::Refused(_) => l.push(b"refused \xB7 ").num(v.passed() as u64).push(b" of "),
    };
    l.num(v.checks.len() as u64).push(b" passed");
    if let (Some(ms), false) = (v.elapsed_ms, v.outcome == Outcome::Running) {
        l.push(b" \xB7 ").num(ms as u64).push(b" ms");
    }
    l.emit(out);
}

/// The checks of the kernel.
pub fn verify(out: &mut impl Sink, v: &Verify<'_>) {
    verify_heading(out, &v.release);
    checks(out, v);
}

/// The heading of the checks, written once when they start.
pub fn verify_heading(out: &mut impl Sink, r: &Release<'_>) {
    heading(out, Some(r), b"checking the kernel");
}

/// A refused boot.
pub fn refusal(out: &mut impl Sink, r: &Refusal<'_>) {
    heading(out, r.checks.as_ref().map(|v| &v.release), b"boot refused");
    wrapped(out, b"", 0, r.title);
    wrapped(out, b"what happened  ", 15, r.what);
    wrapped(out, b"what to do     ", 15, r.remedy);
    wrapped(out, b"reason         ", 15, r.reason);
    if let Some(v) = &r.checks {
        checks(out, v);
    }
    if let Some(s) = r.restart_in_s {
        let mut l = Line::new();
        l.push(b"restart in ").num(s as u64).push(b" s \xB7 any key restarts now");
        l.emit(out);
    }
}

/// The column of the reason a row of kernel setup is locked, or of what
/// was done with one that is only read.
const LOCK: usize = 51;

/// Kernel setup: the sections, the rows of the one the cursor is in, and the
/// help of the row under it.
pub fn setup(out: &mut impl Sink, src: &impl Source, at: &Cursor) {
    heading(out, None, b"kernel setup");
    let mut l = Line::new();
    for s in 0..src.sections() {
        l.push(if s == at.section { b"[" } else { b" " }).push(src.section(s));
        l.push(if s == at.section { b"] " } else { b"  " });
    }
    l.emit(out);
    for r in 0..src.rows(at.section) {
        let row = src.row(at.section, r);
        let mut l = Line::new();
        l.push(if r == at.row { b" > " } else { b"   " }).push(row.name).pad(27).push(row.value);
        if row.changed {
            l.push(b" *");
        }
        if let Some(why) = row.lock {
            /* Beside the value where there is room, else on a line of its own. */
            if l.0.len() >= LOCK || LOCK + 8 + why.len() > WIDTH {
                l.emit(out);
                l = Line::new();
            }
            let fixed = row.kind == Kind::Option;
            l.pad(LOCK).push(if fixed { b"locked: " } else { b"" }).push(why);
        }
        l.emit(out);
    }
    if at.row < src.rows(at.section) {
        wrapped(out, b"    ", 4, src.row(at.section, at.row).help);
    }
    let mut l = Line::new();
    l.num(Cursor::changes(src) as u64)
        .push(b" unsaved \xB7 keys  up/down option \xB7 left/right change \xB7 tab section");
    l.emit(out);
}
