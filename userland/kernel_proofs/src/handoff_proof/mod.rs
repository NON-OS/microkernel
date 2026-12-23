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

//! The verdict on the proof of the kernel, from the loader that reached it
//! to the word every reader in the kernel and in userland takes. Both sides
//! by path.

#[path = "../../../../nonos-bootloader/src/kernel_verify/proof.rs"]
pub mod loader;
#[path = "../../../../src/boot/handoff/types/proof_said.rs"]
pub mod proof_said;

#[cfg(test)]
mod tests;
