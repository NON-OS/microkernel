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

//! The census line of the CPUs, said after the device rows and before the
//! summary: how many CPUs the firmware lists against how many run, or that
//! it lists none and the boot CPU runs alone. Pure, so `hwreport_proofs`
//! reads the very text a boot says. The summary counts this line with
//! the device rows of the rule, so a CPU that did not start turns it red.

/// Why the boot CPU runs alone: no MADT processor list.
pub(super) const ONE_CPU: &str = "one CPU: firmware lists no others";
/// Why fewer CPUs run than the firmware lists.
pub(super) const SOME_DOWN: &str = "some CPUs the firmware lists did not start";

/// Whether the line says `up`.
pub(super) fn cpus_up(listed: bool, planned: usize, online: usize) -> bool {
    !listed || online >= planned
}

/// `[CENSUS] cpu <up|missing> expected=<n> up=<n>[ why=<reason>]`. `listed`
/// is whether the firmware lists its processors, `planned` the CPUs the
/// kernel set out to run (the boot CPU included), `online` those running.
pub(super) fn cpu_line(listed: bool, planned: usize, online: usize, put: &mut dyn FnMut(&[u8])) {
    let (seen, expected, up, why): (&[u8], usize, usize, Option<&str>) = if !listed {
        (b"up", 1, 1, Some(ONE_CPU))
    } else if cpus_up(listed, planned, online) {
        (b"up", planned, online, None)
    } else {
        (b"missing", planned, online, Some(SOME_DOWN))
    };
    put(b"[CENSUS] cpu ");
    put(seen);
    put(b" expected=");
    dec(expected, put);
    put(b" up=");
    dec(up, put);
    if let Some(why) = why {
        put(b" why=");
        put(why.as_bytes());
    }
}

fn dec(n: usize, put: &mut dyn FnMut(&[u8])) {
    let mut digits = [0u8; 20];
    let mut at = digits.len();
    let mut n = n;
    loop {
        at -= 1;
        digits[at] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    put(&digits[at..]);
}
