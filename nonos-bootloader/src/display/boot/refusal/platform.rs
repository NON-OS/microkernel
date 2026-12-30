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
use super::policy::{FIRMWARE, FLOOR, NO_KEY};

/// A clear ends every key the TPM holds, those of another system too, hence the
/// words to have ready first.
const REPAIR: &[u8] = b"Power off fully and try again. If it stays, clear the TPM in the firmware settings. That ends every key in it: first have ready your passphrase or recovery words, and the recovery key of any other system here, such as BitLocker. Recovery in the boot menu starts without it.";

const DELETED: &[u8] = b"Part of the record of the oldest allowed release was deleted from the TPM. It is not started again by itself.";

pub const PLATFORM: [(&[u8], Advice); 18] = [
    (b"Too little memory", Advice {
        title: b"This machine has too little memory",
        what: b"The kernel and the copies handed to it are in place, and what memory is left cannot hold the services N\xD8NOS starts. The line below says how much memory this machine has and the least N\xD8NOS starts in.",
        remedy: b"Give the machine at least that much memory, or start N\xD8NOS on one that has it.",
    }),
    (b"Rollback floor could not be raised", Advice {
        title: b"The TPM did not take this release",
        what: b"This kernel is newer than the oldest release the TPM allows, and the TPM did not record it as the new oldest. Hardened and Air-Gapped start only once it does.",
        remedy: b"Restart once. If it stops here again, start Standard from the boot menu and report this screen with the model of the machine.",
    }),
    (b"Rollback", Advice {
        title: b"This kernel is older than allowed",
        what: b"Its rollback index is below the floor this machine keeps, so a newer release already booted here. Older releases stay refused so known flaws cannot come back.",
        remedy: b"Boot a release at least as new as the last one used on this machine.",
    }),
    (b"TPM rollback floor missing: this loader has no release key", Advice {
        title: b"This loader has no release key",
        what: b"Hardened and Air-Gapped keep older kernels out by a record in the TPM. This loader was built without the release key that guards it, so it can neither read nor start one.",
        remedy: NO_KEY,
    }),
    (b"TPM rollback floor missing: none could be started", FLOOR),
    (b"TPM rollback floor missing", Advice {
        title: b"No TPM 2.0",
        what: b"Hardened and Air-Gapped keep older releases out by a floor in the TPM. This machine has no TPM 2.0 turned on.",
        remedy: FIRMWARE,
    }),
    (b"TPM does not answer", Advice {
        title: b"The TPM does not answer",
        what: b"The machine has a TPM, and it did not answer when asked for the oldest release allowed here. An older kernel could pass, so nothing was started.",
        remedy: b"Power off fully, wait a minute and try again. If it stays, turn the TPM off and on in the firmware settings or update the firmware. Recovery in the boot menu starts without it.",
    }),
    (b"TPM rollback record of another", Advice {
        title: b"The place of the rollback record is taken",
        what: b"Another system, or a loader with another release key, uses the place in the TPM where the oldest allowed release is kept. An older kernel could pass, so nothing was started.",
        remedy: REPAIR,
    }),
    (b"TPM rollback record unreadable", Advice {
        title: b"The rollback record cannot be read",
        what: b"The TPM holds a record of the oldest allowed release, and what is left of it gives none. An older kernel could pass, so nothing was started.",
        remedy: REPAIR,
    }),
    (b"TPM rollback record deleted; the one on the disk remains", Advice {
        title: b"The rollback record was deleted",
        what: DELETED,
        remedy: b"Clear the TPM in the firmware settings. That ends every key in it: first have ready your passphrase or recovery words, and the recovery key of any other system here, such as BitLocker. The record on the disk keeps older kernels out meanwhile.",
    }),
    (b"TPM rollback record deleted", Advice {
        title: b"The rollback record was deleted",
        what: DELETED,
        remedy: b"Clear the TPM in the firmware settings. That ends every key in it: first have ready your passphrase or recovery words, and the recovery key of any other system here, such as BitLocker. Then start the newest release you have.",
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
    (b"This CPU", Advice {
        title: b"This machine is not supported",
        what: b"The processor lacks a feature N\xD8NOS needs; the line below names it.",
        remedy: b"Turn on NX (also called XD or execute disable) in the firmware settings if it is off, or use a 64-bit machine from the last ten years.",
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
