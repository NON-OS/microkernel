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

//! The tools gate of `nonos_disk` for one target, asked of the running
//! kernel: the measurement the loader took (`MkAttestStatus`) and the disk
//! the block layer keeps (the in-use record). Asked when the plan is made
//! and again before the copy; the record is set once a boot, so both
//! answers agree unless no disk was kept at the first.

use nonos_disk::{tools_gate, NonosImage, ToolsFacts, ToolsRefusal};
use nonos_libc::attest_status;

use super::chosen::{ask, backend_code};
use crate::device::BlockDevice;

/// Judges the kernel of the very image the install writes, so the bytes
/// judged are the bytes written.
pub fn tools_gate_for(target: &BlockDevice, image: &NonosImage<'_>) -> Result<(), ToolsRefusal> {
    let facts = ToolsFacts {
        measured: attest_status().map(|a| a.kernel_blake3),
        kernel_file: image.kernel_bin,
        kept_backend: ask().map(|(code, _)| code),
        target_backend: backend_code(target.driver),
    };
    tools_gate(&facts)
}
