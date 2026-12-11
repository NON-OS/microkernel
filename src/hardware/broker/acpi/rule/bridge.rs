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

//! MkAcpiPci narrowing for bridges, the other route to the hazard of L58: AML
//! never rewrites a bridge bus numbers, windows, BARs or secondary
//! status, never turns its I/O, memory or bus decoding on or off, and in
//! Bridge Control may change only parity and SERR reporting. A Bridge
//! Control write resets the secondary bus or moves the VGA and ISA ranges
//! it forwards, and none of the three was refused (NKA-2026-086). Reads are
//! not narrowed.

use super::refusal::Refusal;

const COMMAND: u16 = 0x04;
/// I/O space, memory space and bus master enable: a write keeps all three.
const DECODE: u32 = 0b111;
/// Header type the two BARs of 1; type the one BAR of 2 and its status in the span.
pub const BARS: (u16, u16) = (0x10, 0x18);
/// Primary, secondary and subordinate bus, the I/O, memory and prefetchable
/// windows and their upper halves, and secondary status (header type 1;
/// type 2 keeps its bus numbers and windows in the same span).
pub const ROUTING: (u16, u16) = (0x18, 0x30);
pub const BRIDGE_CONTROL: u16 = 0x3E;
/// The Bridge Control bits AML may change: parity error response and SERR.
const REPORTING: u32 = 0b11;

/// The register `reg` (`len` bytes) as a write of `width` bytes of `value`
/// at `at` puts it, with the bits it does not reach as they are in `now`.
fn written(at: u16, width: u8, value: u32, reg: u16, len: u16, now: u16) -> Option<u32> {
    let end = at.saturating_add(u16::from(width));
    if !(at < reg + len && reg < end) {
        return None;
    }
    let mut out = u32::from(now);
    for byte in 0..len {
        let off = reg + byte;
        if at <= off && off < end {
            let b = (value >> (u32::from(off - at) * 8)) & 0xFF;
            out = (out & !(0xFF << (8 * byte))) | (b << (8 * byte));
        }
    }
    Some(out)
}

/// Whether a write of `width` bytes of `value` at `at` may go to a function
/// whose Header Type byte is `header`, whose Command register reads
/// `command` and whose Bridge Control reads `control`. A write that puts
/// those registers back as they are passes, since AML writes a field whole
/// access unit back.
pub fn bridge_write(
    header: u8,
    at: u16,
    width: u8,
    value: u32,
    command: u16,
    control: u16,
) -> Result<(), Refusal> {
    if !matches!(header & 0x7F, 1 | 2) {
        return Ok(());
    }
    let end = at.saturating_add(u16::from(width));
    let touches = |(lo, hi): (u16, u16)| at < hi && lo < end;
    if touches(BARS) || touches(ROUTING) {
        return Err(Refusal::Bridge);
    }
    if let Some(asked) = written(at, width, value, COMMAND, 2, command) {
        if asked & DECODE != u32::from(command) & DECODE {
            return Err(Refusal::Bridge);
        }
    }
    if let Some(asked) = written(at, width, value, BRIDGE_CONTROL, 2, control) {
        if asked & !REPORTING != u32::from(control) & !REPORTING {
            return Err(Refusal::Bridge);
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tell {
    /// A (function, offset) not seen before: one line, remembered.
    New,
    /// The bound reached: one last line saying the rest go untold.
    Last,
    Quiet,
}

/// Whether a refused bridge write is logged: once per (function, offset)
/// for the first `bound` of them, then once more to say so, then never, so
/// AML looping over offsets cannot fill the log (F-95).
pub fn tell(known: bool, remembered: usize, bound: usize) -> Tell {
    match (known, remembered.cmp(&bound)) {
        (true, _) | (false, core::cmp::Ordering::Greater) => Tell::Quiet,
        (false, core::cmp::Ordering::Less) => Tell::New,
        (false, core::cmp::Ordering::Equal) => Tell::Last,
    }
}
