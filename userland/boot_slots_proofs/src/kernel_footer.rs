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

//! The kernel's footer reader alone, public, so a fuzz target outside this
//! crate can hold it to the loader's parser. The tests in `slots` mount the
//! same file beside the rest of the kernel's slot code.

#[path = "../../../src/security/boot/slots/footer.rs"]
mod footer;

/// The kernel image and its proof, as the kernel splits a signed file.
pub fn regions(file: &[u8]) -> Option<(&[u8], &[u8])> {
    footer::regions(file).map(|r| (r.kernel, r.proof))
}
