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

//! What each step of the splash is called, in the list and in the headline
//! while it runs.

/// What the row names: the step, as a person reads it.
pub(super) fn name(stage: usize) -> &'static [u8] {
    match stage {
        1 => b"Firmware and display",
        2 => b"Platform security",
        3 => b"Hardware and memory",
        4 => b"Load the kernel",
        5 => b"Measure the kernel, BLAKE3",
        6 => b"Kernel signature, Ed25519 and ML-DSA-65",
        7 if cfg!(feature = "dev-attest") => b"Kernel Merkle path, development",
        7 => b"Kernel STARK proof",
        8 => b"Read the kernel image",
        9 => b"Hand off to the kernel",
        _ => b"Start N\xD8NOS",
    }
}

/// The headline while a step runs.
pub(super) fn doing(stage: usize) -> &'static [u8] {
    match stage {
        1 => b"Starting the display",
        2 => b"Checking platform security",
        3 => b"Reading the hardware",
        4 => b"Loading the kernel",
        5 => b"Measuring the kernel",
        6 => b"Checking the kernel signature",
        7 if cfg!(feature = "dev-attest") => b"Checking the kernel path",
        7 => b"Checking the kernel proof",
        8 => b"Reading the kernel image",
        9 => b"Handing off to the kernel",
        _ => b"Starting N\xD8NOS",
    }
}
