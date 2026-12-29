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

//! Where the stage stopped, and why: the codes left in `STAGE1_STATUS`,
//! and the line the console shows for each.

/// Where the stage stopped, and why: the value left in `STAGE1_STATUS`.
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    BadBootArgs = 0x10,
    BadAdt = 0x20,
    BadMachine = 0x30,
    /// RAM the identity map cannot describe in whole gigabytes.
    BadMap = 0x35,
    /// No MMU setting tried on a spare core came back with the caches on.
    NoMmu = 0x36,
    /// No room in the RAM of the payload for the arena.
    NoArena = 0x38,
    TreeTooLarge = 0x40,
    /// Everything up to the tree of the kernel is done, and no kernel is carried.
    NoKernel = 0x50,
    /// A kernel header whose image is empty, too long, or past what iBoot
    /// loaded.
    BadCarry = 0x51,
    /// The image of the kernel is not one the loader reads.
    KernelImage = 0x52,
    /// The kernel is signed by someone the stage does not trust.
    KernelSigner = 0x53,
    /// A signature over the kernel does not hold.
    KernelSignature = 0x54,
    /// The kernel carries no self-attestation proof.
    KernelNoProof = 0x55,
    /// The kernel self-attestation does not hold against the enrolled root.
    KernelAttestation = 0x56,
    /// The admitted kernel is not one the loader places: not a
    /// self-relocating AArch64 ET_DYN linked low with an arm64 Image header,
    /// or its segments are malformed (`kernel_load::Unplaceable`).
    KernelUnplaceable = 0x57,
    /// The kernel was checked, admitted and placed, and is entered next.
    /// Written just before the branch; nothing of the stage runs after it.
    KernelEntering = 0x58,
    /// RAM holds no 2 MiB block for the kernel clear of everything in use.
    NoKernelRoom = 0x59,
    /// iBoot left no `random-seed` in `/chosen`, or a short one, and the
    /// kernel has no other entropy on this machine to start from.
    NoSeed = 0x5A,
    /// The memory map for the kernel could not be written.
    NoHandoffMap = 0x5B,
    /// The signed rollback index of the kernel is below the floor of the stage.
    KernelBelowFloor = 0x5C,
    /// The execute window of the core cannot hold the kernel.
    NoWindowRoom = 0x5D,
}

impl Stop {
    pub(super) fn says(self) -> &'static [u8] {
        match self {
            Stop::BadBootArgs => b"the boot arguments are not ones this stage reads",
            Stop::BadAdt => b"the Apple device tree could not be read",
            Stop::BadMachine => b"the device tree does not describe a machine this stage boots",
            Stop::BadMap => b"RAM is not in whole gigabytes the stage can map",
            Stop::NoMmu => b"no MMU setting a spare core tried came back",
            Stop::NoArena => b"no room for the stage's arena",
            Stop::TreeTooLarge => b"the kernel's device tree did not fit",
            Stop::NoKernel => b"no kernel is carried; stopped here",
            Stop::BadCarry => b"the carried kernel's header is not one this stage reads",
            Stop::KernelImage => b"the kernel's image is not one the loader reads",
            Stop::KernelSigner => b"the kernel is not signed by the keys this stage trusts",
            Stop::KernelSignature => b"a signature over the kernel does not hold",
            Stop::KernelNoProof => b"the kernel carries no self-attestation",
            Stop::KernelAttestation => b"the kernel's self-attestation does not hold",
            Stop::KernelUnplaceable => b"the kernel is not an image the stage can place",
            Stop::KernelEntering => b"entering the kernel",
            Stop::NoKernelRoom => b"no room in RAM for the kernel clear of what is in use",
            Stop::NoWindowRoom => b"the kernel does not fit where this core executes code",
            Stop::NoSeed => b"no random-seed in /chosen for the kernel's entropy",
            Stop::NoHandoffMap => b"the kernel's memory map could not be written",
            Stop::KernelBelowFloor => {
                b"the kernel is older than this stage's rollback floor allows"
            }
        }
    }
}
