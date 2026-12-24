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

//! The Privacy page list of what this machine has sent since boot: a row
//! per destination (`state/sent.rs`), what it is in plain words
//! (`sent_what.rs`) then the protocol and address on the label, how much
//! went and when on the line under it; then, when the ledger had to drop
//! the oldest, a row that says how many.

use nonos_app_skeleton::PaintBuffer;
use nonos_sent_ledger::flow::Proto;
use nonos_sent_ledger::ledger::Entry;
use nonos_toolkit::widgets::{Rect, Row, Scrolled};

use crate::settings::state::sent::Asked;
use crate::settings::state::State;
use crate::wifi::{Lease, NetStatus};

use super::sent_what::what;
use super::valbuf::ValBuf;

/// Entry `index` at `at`, in content coordinates.
pub fn paint(fb: &mut PaintBuffer, state: &State, index: usize, scroll: u32, at: Rect) {
    let s = &state.sent;
    let to = &mut Scrolled::new(fb, scroll);
    if index >= s.count.max(1) {
        let mut b = ValBuf::new();
        b.push_dec(s.dropped);
        b.push_str(" older destinations dropped to make room");
        return Row::new(b.as_str()).draw(to, at);
    }
    let Some(e) = s.rows.get(index).copied().flatten() else {
        let why = match s.asked {
            Asked::NoService => "The network stack did not answer",
            Asked::Unasked | Asked::Read => "Nothing sent since boot",
        };
        return Row::new(why).draw(to, at);
    };
    let (label, note) = (named(&e, lease(state)), note(&e));
    Row::new(label.as_str()).note(note.as_str()).draw(to, at);
}

/// The lease this machine holds, if the page read one.
pub fn lease(state: &State) -> Option<&Lease> {
    match &state.wifi_diag.net {
        NetStatus::Bound { lease, .. } => Some(lease),
        _ => None,
    }
}

/// "This network's router: 192.168.1.1 port 53, UDP".
pub fn named(e: &Entry, lease: Option<&Lease>) -> ValBuf {
    let mut b = ValBuf::new();
    b.push_str(what(&e.dest, lease));
    b.push_str(": ");
    b.push_str(label(e).as_str());
    b
}

/// "1.2.3.4 port 443, TCP", "10.0.2.2, ARP", "Ethernet type 86dd".
pub fn label(e: &Entry) -> ValBuf {
    let mut b = ValBuf::new();
    let d = e.dest;
    if let Proto::Ether(t) = d.proto {
        b.push_str("Ethernet type ");
        b.push_hex16(t);
        return b;
    }
    b.push_ipv4(d.addr);
    if d.port != 0 {
        b.push_str(" port ");
        b.push_dec(u32::from(d.port));
    }
    b.push_str(match d.proto {
        Proto::Tcp => ", TCP",
        Proto::Udp => ", UDP",
        Proto::Icmp => ", ICMP",
        Proto::Arp => ", ARP",
        Proto::Ip(_) | Proto::Ether(_) => ", IP protocol ",
    });
    if let Proto::Ip(n) = d.proto {
        b.push_dec(u32::from(n));
    }
    b
}

/// "4 frames, 312 bytes, 12 s to 3 min after boot".
pub fn note(e: &Entry) -> ValBuf {
    let mut b = ValBuf::new();
    b.push_dec(e.frames);
    b.push_str(if e.frames == 1 { " frame, " } else { " frames, " });
    size(&mut b, e.bytes);
    b.push_str(", ");
    span(&mut b, e.first_ms);
    if e.last_ms / 1000 != e.first_ms / 1000 {
        b.push_str(" to ");
        span(&mut b, e.last_ms);
    }
    b.push_str(" after boot");
    b
}

fn size(b: &mut ValBuf, bytes: u64) {
    let (n, unit) = match bytes {
        0..=9_999 => (bytes, " bytes"),
        10_000..=10_239_999 => (bytes / 1024, " KiB"),
        _ => (bytes / (1024 * 1024), " MiB"),
    };
    b.push_dec(u32::try_from(n).unwrap_or(u32::MAX));
    b.push_str(unit);
}

fn span(b: &mut ValBuf, ms: u64) {
    let s = ms / 1000;
    let (n, unit) = match s {
        0..=119 => (s, " s"),
        120..=7_199 => (s / 60, " min"),
        _ => (s / 3600, " h"),
    };
    b.push_dec(u32::try_from(n).unwrap_or(u32::MAX));
    b.push_str(unit);
}
