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

//! Refusals about the machine and the rollback floor.

use super::advice::Advice;

pub const PLATFORM: [(&[u8], Advice); 7] = [
    (b"Rollback", Advice {
        title: b"This kernel is older than allowed",
        what: b"Its rollback index is below the floor this machine keeps, so a newer release already booted here. Older releases stay refused so known flaws cannot come back.",
        remedy: b"Boot a release at least as new as the last one used on this machine.",
    }),
    (b"Security policy enforcement failed", Advice {
        title: b"This machine lacks what the entry requires",
        what: b"The entry you chose needs hardware or firmware settings this machine does not have on. The boot menu lists what is missing under each entry.",
        remedy: b"Restart and choose an entry the menu shows as met here, or turn on Secure Boot, the TPM and RDRAND in the firmware.",
    }),
    (b"Insufficient entropy", Advice {
        title: b"Not enough randomness",
        what: b"The loader could not gather enough randomness from the hardware to make the keys of this boot.",
        remedy: b"Turn on RDRAND or the TPM in the firmware settings. A virtual machine needs a virtio-rng device.",
    }),
    (b"Hardware requirements not met", Advice {
        title: b"This machine is not supported",
        what: b"The processor lacks a feature N\xD8NOS needs, such as NX or 36-bit physical addresses.",
        remedy: b"Use a 64-bit machine from the last ten years, or check the firmware settings.",
    }),
    (b"Memory layout", Advice {
        title: b"The firmware layout is not supported",
        what: b"The loader checked the way into the kernel before leaving the firmware, and one part of it would not be in reach. Going on would have reset the machine without a word.",
        remedy: b"Turn off 5-level paging (LA57) in the firmware if it is on, or update the firmware. Report the reason below with the model of the machine.",
    }),
    (b"The kernel in memory", Advice {
        title: b"The kernel changed after it was checked",
        what: b"The kernel passed every check, and what lies in memory now is not that kernel. A device may have written there, or the memory is failing. Nothing of it was run.",
        remedy: b"Unplug devices you do not trust and restart. If it comes back, test the memory of the machine.",
    }),
    (b"Not enough memory", Advice {
        title: b"Not enough memory to start",
        what: b"The firmware had no free memory left where the kernel needs it.",
        remedy: b"Remove devices that are not needed to start, or use a machine with more memory.",
    }),
];
