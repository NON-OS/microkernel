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

//! The bridge narrowing of MkAcpiPci, against a byte-level model of what each
//! write does: on a bridge a write may not touch the BARs (0x10-0x17) or
//! the routing (0x18-0x2F), may not change I/O, memory or bus decoding in
//! Command, and may change only parity and SERR in Bridge Control (0x3E);
//! a function that is no bridge is never narrowed (NKA-2026-086).

use super::rule::{bridge_write, Refusal, BARS, BRIDGE_CONTROL, ROUTING};

fn writes() -> impl Iterator<Item = (u16, u8)> {
    [1u8, 2, 4].into_iter().flat_map(|w| (0..0x100u16).step_by(w.into()).map(move |at| (at, w)))
}

/// The bytes of config space a write puts, over `now` as it reads.
fn apply(now: &[u8; 0x100], at: u16, w: u8, value: u32) -> [u8; 0x100] {
    let mut out = *now;
    for i in 0..u16::from(w) {
        out[usize::from(at + i)] = (value >> (8 * i)) as u8;
    }
    out
}

fn word(space: &[u8; 0x100], at: u16) -> u16 {
    u16::from_le_bytes([space[usize::from(at)], space[usize::from(at) + 1]])
}

fn expected(now: &[u8; 0x100], at: u16, w: u8, value: u32) -> bool {
    let end = at + u16::from(w);
    let touches = |(lo, hi): (u16, u16)| at < hi && lo < end;
    if touches(BARS) || touches(ROUTING) {
        return false;
    }
    let after = apply(now, at, w, value);
    let decode = |s: &[u8; 0x100]| word(s, 0x04) & 0b111;
    let control = |s: &[u8; 0x100]| word(s, BRIDGE_CONTROL) & !0b11;
    decode(&after) == decode(now) && control(&after) == control(now)
}

#[test]
fn every_write_to_a_bridge_against_the_model() {
    for header in [0x01u8, 0x81, 0x02, 0x82] {
        for (command, control) in [(0u16, 0u16), (0x0007, 0x0003), (0x0106, 0x0040), (0xFFFF, 0xFFFF)] {
            let mut now = [0u8; 0x100];
            now[4..6].copy_from_slice(&command.to_le_bytes());
            now[0x3E..0x40].copy_from_slice(&control.to_le_bytes());
            for (at, w) in writes() {
                for value in [0u32, 0xFFFF_FFFF, 0x0040_0003, 0x0000_0007, 0x0004, 0x0001_0000] {
                    let got = bridge_write(header, at, w, value, command, control).is_ok();
                    let want = expected(&now, at, w, value);
                    assert_eq!(got, want, "{header:#x} {at:#x}/{w} {value:#x} cmd {command:#x} ctl {control:#x}");
                }
            }
        }
    }
}

#[test]
fn the_audits_secondary_bus_reset_is_refused() {
    // A 16-bit write of 0x0040 at 0x3E: Secondary Bus Reset.
    assert_eq!(bridge_write(0x01, 0x3E, 2, 0x0040, 0, 0), Err(Refusal::Bridge));
    assert_eq!(bridge_write(0x01, 0x3E, 2, 0x0003, 0, 0), Ok(()), "parity and SERR may change");
    assert_eq!(bridge_write(0x01, 0x04, 2, 0x0003, 0, 0), Err(Refusal::Bridge), "memory and I/O decode");
    assert_eq!(bridge_write(0x01, 0x10, 4, 0xFEE0_0000, 0, 0), Err(Refusal::Bridge), "a BAR");
}

#[test]
fn other_functions_are_not_narrowed() {
    for header in [0x00u8, 0x80, 0x7F, 0x03] {
        for (at, w) in writes() {
            assert_eq!(bridge_write(header, at, w, u32::MAX, 0, 0), Ok(()), "{header:#x}");
        }
    }
}
