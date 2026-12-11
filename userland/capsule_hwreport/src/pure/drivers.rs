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

//! The drivers of the boot log: each `[HW] vvvv:dddd cc/ss driven by
//! driver_<x>` line (src/hardware/inventory/report_text.rs) joined to the
//! last line the spawn plan wrote for the prefix of that driver, `DRIVER-<X>`:
//!
//! ```text
//! [DRIVER-X] capsule spawned                  bound (capsule_boot/run.rs)
//! [DRIVER-X] restarted after it ended         bound
//! [DRIVER-X] <why>, not spawned               failed no-device (bringup)
//! [DRIVER-X] turned off at setup, not spawned failed spawn-refused
//! [ERROR] DRIVER-X: <message>                 failed, by the message (capsule_boot/error.rs)
//! [WARN] DRIVER-X: ended again after ...      failed crashed (supervisor/watch.rs)
//! [BRINGUP] t=.. dev=DRIVER-X ev=gave-up ...  failed timeout (bringup/live.rs)
//! ```
//!
//! A message not known here is handed on as it is, and the report writes it
//! as `other`. Only whole lines are read; a driver with no spawn line in the
//! tail gets no driver line.

use nonos_hwreport::driver::Driver;

/// Spawn error messages and the reason each is: refused by policy, or the
/// capsule could not be set up.
const MESSAGES: [(&[u8], &[u8]); 15] = [
    (b"not built into this kernel", b"spawn-refused"),
    (b"not started under this boot profile", b"spawn-refused"),
    (b"refused, ", b"spawn-refused"),
    (b"N\xc3\x98NOS ID cert ", b"spawn-refused"),
    (b"trust-anchor signature ", b"spawn-refused"),
    (b"capsule manifest ", b"spawn-refused"),
    (b"capsule ZK attestation failed", b"spawn-refused"),
    (b"the developer workbench it runs in is stopped", b"spawn-refused"),
    (b"capsule ELF load failed", b"init-failed"),
    (b"process creation failed", b"init-failed"),
    (b"address space allocation failed", b"init-failed"),
    (b"service endpoint registration failed", b"init-failed"),
    (b"reply inbox name refused", b"init-failed"),
    (b"killed while it was being installed", b"crashed"),
    (b"ended again after ", b"crashed"),
];

/// Whether boot log prefix `p` is the one of the spawn plan for `label`:
/// the prefix lower-cased, with each '-' read as '_'.
fn same(p: &[u8], label: &[u8]) -> bool {
    let norm = |b: &u8| if *b == b'-' { b'_' } else { b.to_ascii_lowercase() };
    p.len() == label.len() && p.iter().map(norm).eq(label.iter().copied())
}

fn reason(msg: &[u8]) -> &[u8] {
    MESSAGES.iter().find(|(m, _)| msg.starts_with(m)).map_or(msg, |(_, r)| r)
}

/// What one log line says of driver `label`: Some(None) bound, Some(Some(why))
/// failed, None nothing.
fn said<'a>(line: &'a [u8], label: &[u8]) -> Option<Option<&'a [u8]>> {
    let rest = line.strip_prefix(b"[")?;
    let close = rest.windows(2).position(|w| w == b"] ")?;
    let (tag, msg) = (&rest[..close], &rest[close + 2..]);
    if tag == b"ERROR" || tag == b"WARN" {
        let at = msg.windows(2).position(|w| w == b": ")?;
        let (p, m) = (&msg[..at], &msg[at + 2..]);
        let ours = same(p, label) && (tag == b"ERROR" || m.starts_with(b"ended again after "));
        return ours.then(|| Some(reason(m)));
    }
    if tag == b"BRINGUP" {
        let mut f = msg.split(|b| *b == b' ').skip(1);
        let dev = f.next()?.strip_prefix(b"dev=")?;
        let gave_up = f.next() == Some(b"ev=gave-up");
        return (same(dev, label) && gave_up).then_some(Some(b"timeout".as_slice()));
    }
    if !same(tag, label) {
        return None;
    }
    match msg {
        b"capsule spawned" | b"restarted after it ended" => Some(None),
        b"turned off at setup, not spawned" => Some(Some(b"spawn-refused")),
        m if m.ends_with(b", not spawned") => Some(Some(b"no-device")),
        _ => None,
    }
}

/// `vvvv:dddd cc/ss driven by driver_<x>`: the ids and `driver_<x>`.
fn hw(line: &[u8]) -> Option<(u16, u16, &[u8])> {
    let rest = line.strip_prefix(b"[HW] ")?;
    let id = rest.get(..9).filter(|id| id[4] == b':')?;
    let hex = |h: &[u8]| {
        h.iter().try_fold(0u16, |v, b| Some(v << 4 | char::from(*b).to_digit(16)? as u16))
    };
    let [b' ', a, b, b'/', c, d] = rest.get(9..15)? else { return None };
    if ![a, b, c, d].iter().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    let label = rest.get(15..)?.strip_prefix(b" driven by ")?;
    label.starts_with(b"driver_").then_some((hex(&id[..4])?, hex(&id[5..])?, label))
}

/// Each driver the log names with an outcome, in the order of its `[HW]` lines.
pub fn each<'a>(tail: &'a [u8], mut found: impl FnMut(Driver<'a>)) {
    let Some(end) = tail.iter().rposition(|b| *b == b'\n') else { return };
    let whole = &tail[..end];
    for (vendor, device, label) in whole.split(|b| *b == b'\n').filter_map(hw) {
        let last = whole.split(|b| *b == b'\n').rev().find_map(|l| said(l, label));
        if let Some(failed) = last {
            let name = &label[b"driver_".len()..];
            found(Driver { name, vendor, device, failed });
        }
    }
}
