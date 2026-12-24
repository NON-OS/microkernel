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

//! The trackpad in the kernel (docs/apple/input-pad.md): its firmware taken
//! from the modules of the boot and lent to MTP through its DART, and what
//! the console says of it. The keyboard runs on whatever comes of it.

use super::super::coproc_memory::{CoprocMemory, DmaFrames, DmaSpace};
use super::super::dchid_pad::PadOff;
use super::super::firmware_modules::*;
use super::super::pad_firmware::{image, NoFirmware};
use crate::crypto::hash::sha256;
use crate::security::boot::modules::module_bytes;

pub(super) const UP: &str = "the built-in trackpad is up";
pub(super) const LOST: &str = "the trackpad is off: its driver does not read";

/// The firmware for interface `iface`, mapped for MTP: its device address
/// and length.
pub(super) fn load<S: DmaSpace, F: DmaFrames>(
    memory: &mut CoprocMemory<S, F>,
    iface: u8,
) -> Result<(u64, u32), NoFirmware> {
    let manifest = module_bytes(MODULE_KIND_FIRMWARE_MANIFEST, MAX_MANIFEST);
    let file = module_bytes(MODULE_KIND_PAD_FIRMWARE, MAX_FILE);
    let image = image(manifest, file, iface, sha256)?;
    let at = memory.lend(&image).ok_or(NoFirmware::NoMemory)?;
    Ok((at, u32::try_from(image.len()).map_err(|_| NoFirmware::Header)?))
}

pub(super) fn why(off: PadOff<NoFirmware>) -> &'static str {
    match off {
        PadOff::NotEnabled => "the trackpad is off: MTP did not enable it",
        PadOff::ResetLine => "the trackpad is off: it needs a reset line this kernel cannot drive",
        PadOff::Firmware(NoFirmware::NoManifest) => "the trackpad is off: no firmware.manifest",
        PadOff::Firmware(NoFirmware::Manifest) => {
            "the trackpad is off: firmware.manifest is out of form"
        }
        PadOff::Firmware(NoFirmware::NoFile) => "the trackpad is off: no tpmtfw-j813.bin",
        PadOff::Firmware(NoFirmware::Unlisted) => {
            "the trackpad is off: firmware.manifest does not list tpmtfw-j813.bin"
        }
        PadOff::Firmware(NoFirmware::Differs) => {
            "the trackpad is off: tpmtfw-j813.bin is not the file firmware.manifest lists"
        }
        PadOff::Firmware(NoFirmware::Header) => {
            "the trackpad is off: the header of tpmtfw-j813.bin does not hold"
        }
        PadOff::Firmware(NoFirmware::NoMemory) => "the trackpad is off: no memory for its firmware",
        PadOff::NotLoaded => "the trackpad is off: MTP did not take its firmware",
        PadOff::NotReady => "the trackpad is off: it did not start with its firmware",
        PadOff::NoSurface => "the trackpad is off: it did not give the size of its surface",
    }
}
