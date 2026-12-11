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

//! The grant rule held to the facts a test chooses: no NET_ANON gets none, a
//! family the kernel proved neither the policy nor the program in gets none,
//! a box is read from the argv of the kernel alone and carries its destinations.

use nonos_linux_policy::vouch::vouched_hash;
use nonos_linux_policy::{unlisted, LinuxAppPolicy};

mod fronts;
mod kernel;
mod reach;
mod rows;
mod vouched;

use kernel::Kernel;

const PID: u32 = 0x7F;

const PROGRAM: [u8; 32] = [7; 32];

fn policy(mask: u64) -> [u8; 256] {
    LinuxAppPolicy { mask, ..unlisted(PROGRAM) }.encode()
}

/// A family of generation 5 that proved `PROGRAM` and had `policy` verified.
fn family(policy: &[u8]) -> Kernel {
    let k = Kernel::default();
    k.family(PID, 5, &[PROGRAM, vouched_hash(policy)]);
    k
}

fn boxed(word: &[u8]) -> Kernel {
    let k = Kernel {
        argv: Some([&b"linux\0--box\0"[..], word, b"\0curl"].concat()),
        ..Default::default()
    };
    k.family(PID, 9, &[]);
    k
}
