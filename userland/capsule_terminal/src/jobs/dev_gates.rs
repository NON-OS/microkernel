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

//! The gate of each call that needs a capability a person may grant an app
//! (nonos_dev's words): the call's number, and every capability its gate
//! needs, as abi/syscalls.toml publishes them (`caps = [...]`, all of them).
//! dev_refused.rs reads a `[CAP-DENY] syscall=` line by it. The proofs hold
//! it to the published table (terminal_line_proofs, dev_refused_tests).

/// The number of a call from its four letters, the first in the low byte.
const fn tag(letters: &[u8; 4]) -> u64 {
    u32::from_le_bytes(*letters) as u64
}

pub const GATES: &[(u64, u64)] = &[
    (tag(b"MPJB"), 0x8),
    (tag(b"MJOB"), 0x8),
    (tag(b"MIRC"), 0x8),
    (tag(b"MIED"), 0x1000000000),
    (tag(b"MCLD"), 0x19),
    (tag(b"MUOD"), 0x10000000000),
    (tag(b"MDRD"), 0x40),
    (tag(b"MSRD"), 0x8),
    (tag(b"MISD"), 0x8),
    (tag(b"MFAF"), 0x4),
    (tag(b"MIRF"), 0x8),
    (tag(b"MCVF"), 0x19),
    (tag(b"MDBG"), 0x100),
    (tag(b"MSRG"), 0x1000),
    (tag(b"MSSH"), 0x1000),
    (tag(b"MICL"), 0x8),
    (tag(b"MKIL"), 0x8),
    (tag(b"MSRL"), 0x1000),
    (tag(b"MSVL"), 0x8),
    (tag(b"GDIM"), 0x800),
    (tag(b"MDIM"), 0x4000040),
    (tag(b"MPIN"), 0x8),
    (tag(b"MPPN"), 0x100001000),
    (tag(b"MSPN"), 0x100000000019),
    (tag(b"MTRN"), 0x8),
    (tag(b"MDHO"), 0x4000040),
    (tag(b"MMAP"), 0x10),
    (tag(b"MUMP"), 0x10),
    (tag(b"MUOP"), 0x10000000000),
    (tag(b"MISP"), 0x8),
    (tag(b"MTSP"), 0x8),
    (tag(b"MPUP"), 0x100001000),
    (tag(b"MIRQ"), 0x8),
    (tag(b"MSFR"), 0x2000),
    (tag(b"MTGR"), 0x8),
    (tag(b"MDIR"), 0x4000040),
    (tag(b"MUOR"), 0x10000000000),
    (tag(b"MSPR"), 0x4000),
    (tag(b"MERR"), 0x8),
    (tag(b"MSVR"), 0x8),
    (tag(b"MDIS"), 0x82000),
    (tag(b"MUOS"), 0x10000000000),
    (tag(b"MDUS"), 0x82000),
    (tag(b"MSAT"), 0x2000),
    (tag(b"MWAT"), 0x8),
    (tag(b"MSCT"), 0x4),
    (tag(b"MFRT"), 0x8),
    (tag(b"MIRT"), 0x8),
    (tag(b"MPRT"), 0x10),
    (tag(b"MDST"), 0x40),
    (tag(b"MOUT"), 0x8),
    (tag(b"MIEW"), 0x1000000000),
    (tag(b"MSEW"), 0x8),
    (tag(b"MSFW"), 0x1000),
    (tag(b"MSOW"), 0x8),
    (tag(b"MDPW"), 0x4000040),
    (tag(b"MDVW"), 0x800),
    (tag(b"MPVW"), 0x8),
    (tag(b"MIRY"), 0x8),
    (tag(b"MTTY"), 0x8),
];
