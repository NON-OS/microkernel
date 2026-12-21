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

//! The one comparison a start makes before it creates anything and the load
//! makes again before it maps: the bytes of the image, only for a verdict
//! whose measurement is their digest (`capsule_attest::mapped`).

use super::super::super::spec::SpawnError;
use crate::security::capsule_attest::{mapped, MeasuredImage};

/// The bytes of `image` when `measurement`, that of the verdict of the
/// start, is its digest: a verdict of other bytes gets none, ENOEXEC.
pub(super) fn bound<'i>(
    image: &MeasuredImage<'i>,
    measurement: &[u8; 32],
) -> Result<&'i [u8], SpawnError> {
    let Some(elf) = mapped(measurement, image.digest(), image.bytes()) else {
        crate::sys::serial::println(b"[SPAWN] refused: the verdict is of another image");
        return Err(SpawnError::ElfLoad);
    };
    Ok(elf)
}
