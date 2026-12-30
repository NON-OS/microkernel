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

//! When the timer of a CPU came so late that the CPU held interrupts off
//! for longer than `HELD_OFF_MS`, and the line a development kernel says of
//! it. The timer is armed for a time (wake_timer.rs); a firing taken past
//! that time by more than the bound was held off by the code it interrupts,
//! which opened interrupts at the address the firing returns to, or the CPU
//! did not run at all meanwhile. Pure, so `kernel_proofs` holds it; no lock,
//! no heap.

/// The longest a CPU may hold interrupts off before it is said.
pub const HELD_OFF_MS: u64 = 100;
/// Lines said at most, a boot.
pub const LINES_MAX: u32 = 16;
/// Room for one line.
pub const LINE_MAX: usize = 96;

const NS_PER_MS: u64 = 1_000_000;

/// Whether a firing that came late says interrupts were held off: not one
/// taken in user mode, nor one that ended the idle halt (`sti; hlt`), as
/// interrupts were open the whole time in both; its lateness is the CPU or
/// its timer not run.
pub const fn held_off(from_user: bool, halted: bool) -> bool {
    !from_user && !halted
}

/// How late, in whole milliseconds, a firing at `now_ns` came for a timer
/// armed for `armed_ns`, when that is past the bound; None for one on time,
/// and so for a timer armed for no time (`u64::MAX`).
pub const fn late_ms(now_ns: u64, armed_ns: u64) -> Option<u64> {
    if now_ns <= armed_ns {
        return None;
    }
    let ms = (now_ns - armed_ns) / NS_PER_MS;
    if ms > HELD_OFF_MS {
        Some(ms)
    } else {
        None
    }
}

/// The line for `cpu`, whose timer came `ms` late into kernel code at
/// `rip`; its length in `out`.
pub fn line(out: &mut [u8; LINE_MAX], cpu: u64, ms: u64, rip: u64) -> usize {
    let mut n = 0;
    let mut put = |bytes: &[u8]| {
        for &b in bytes {
            if n < LINE_MAX {
                out[n] = b;
                n += 1;
            }
        }
    };
    put(b"[IRQOFF] cpu ");
    put(dec(cpu, &mut [0; 20]));
    put(b" timer ");
    put(dec(ms, &mut [0; 20]));
    put(b" ms late, interrupts on again at rip ");
    let mut hex = [0u8; 18];
    hex[..2].copy_from_slice(b"0x");
    for (i, slot) in hex[2..].iter_mut().enumerate() {
        *slot = b"0123456789abcdef"[((rip >> ((15 - i) * 4)) & 0xf) as usize];
    }
    put(&hex);
    n
}

fn dec(mut v: u64, buf: &mut [u8; 20]) -> &[u8] {
    let mut k = buf.len();
    loop {
        k -= 1;
        buf[k] = b'0' + (v % 10) as u8;
        v /= 10;
        if v == 0 {
            break;
        }
    }
    &buf[k..]
}
