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

pub const GATES: &[(u64, u64)] = &[
    (0x424a504d, 0x8),            // MPJB
    (0x424f4a4d, 0x8),            // MJOB
    (0x4352494d, 0x8),            // MIRC
    (0x4445494d, 0x1000000000),   // MIED
    (0x444c434d, 0x19),           // MCLD
    (0x444f554d, 0x10000000000),  // MUOD
    (0x4452444d, 0x40),           // MDRD
    (0x4452534d, 0x8),            // MSRD
    (0x4453494d, 0x8),            // MISD
    (0x4641464d, 0x4),            // MFAF
    (0x4652494d, 0x8),            // MIRF
    (0x4656434d, 0x19),           // MCVF
    (0x4742444d, 0x100),          // MDBG
    (0x4752534d, 0x1000),         // MSRG
    (0x4853534d, 0x1000),         // MSSH
    (0x4c43494d, 0x8),            // MICL
    (0x4c494b4d, 0x8),            // MKIL
    (0x4c52534d, 0x1000),         // MSRL
    (0x4c56534d, 0x8),            // MSVL
    (0x4d494447, 0x800),          // GDIM
    (0x4d49444d, 0x4000040),      // MDIM
    (0x4e49504d, 0x8),            // MPIN
    (0x4e50504d, 0x100001000),    // MPPN
    (0x4e50534d, 0x100000000019), // MSPN
    (0x4e52544d, 0x8),            // MTRN
    (0x4f48444d, 0x4000040),      // MDHO
    (0x50414d4d, 0x10),           // MMAP
    (0x504d554d, 0x10),           // MUMP
    (0x504f554d, 0x10000000000),  // MUOP
    (0x5053494d, 0x8),            // MISP
    (0x5053544d, 0x8),            // MTSP
    (0x5055504d, 0x100001000),    // MPUP
    (0x5152494d, 0x8),            // MIRQ
    (0x5246534d, 0x2000),         // MSFR
    (0x5247544d, 0x8),            // MTGR
    (0x5249444d, 0x4000040),      // MDIR
    (0x524f554d, 0x10000000000),  // MUOR
    (0x5250534d, 0x4000),         // MSPR
    (0x5252454d, 0x8),            // MERR
    (0x5256534d, 0x8),            // MSVR
    (0x5349444d, 0x82000),        // MDIS
    (0x534f554d, 0x10000000000),  // MUOS
    (0x5355444d, 0x82000),        // MDUS
    (0x5441534d, 0x2000),         // MSAT
    (0x5441574d, 0x8),            // MWAT
    (0x5443534d, 0x4),            // MSCT
    (0x5452464d, 0x8),            // MFRT
    (0x5452494d, 0x8),            // MIRT
    (0x5452504d, 0x10),           // MPRT
    (0x5453444d, 0x40),           // MDST
    (0x54554f4d, 0x8),            // MOUT
    (0x5745494d, 0x1000000000),   // MIEW
    (0x5745534d, 0x8),            // MSEW
    (0x5746534d, 0x1000),         // MSFW
    (0x574f534d, 0x8),            // MSOW
    (0x5750444d, 0x4000040),      // MDPW
    (0x5756444d, 0x800),          // MDVW
    (0x5756504d, 0x8),            // MPVW
    (0x5952494d, 0x8),            // MIRY
    (0x5954544d, 0x8),            // MTTY
];
