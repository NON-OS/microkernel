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

//! The firmware of the trackpad of the MacBook Air M5 as the first stage
//! handed it over (docs/apple/firmware.md): used only when the manifest
//! beside it is in form and lists it with the size and SHA-256 it has, and
//! its own header holds.

extern crate alloc;
use alloc::vec::Vec;

use super::firmware_hidf::payload;
use super::firmware_manifest::{Manifest, Refused};

/// The file, as the manifest names it.
pub const FILE: &str = "tpmtfw-j813.bin";

/// Why there is no firmware to load.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoFirmware {
    NoManifest,
    /// The manifest is out of form.
    Manifest,
    NoFile,
    /// The manifest does not list the file.
    Unlisted,
    /// The file is of another size or hash than the manifest says.
    Differs,
    /// The header of the file does not hold.
    Header,
    NoMemory,
}

/// The bytes to load for interface `iface`.
pub fn image(
    manifest: Option<&[u8]>,
    file: Option<&[u8]>,
    iface: u8,
    sha256: impl Fn(&[u8]) -> [u8; 32],
) -> Result<Vec<u8>, NoFirmware> {
    let manifest = manifest.ok_or(NoFirmware::NoManifest)?;
    let manifest = Manifest::parse(manifest).map_err(|_| NoFirmware::Manifest)?;
    let file = file.ok_or(NoFirmware::NoFile)?;
    manifest.check(FILE, file, sha256).map_err(|r| match r {
        Refused::NotListed => NoFirmware::Unlisted,
        _ => NoFirmware::Differs,
    })?;
    let mut out = Vec::new();
    out.try_reserve_exact(file.len()).map_err(|_| NoFirmware::NoMemory)?;
    out.resize(file.len(), 0);
    let len = payload(file, iface, &mut out).map_err(|_| NoFirmware::Header)?;
    out.truncate(len);
    Ok(out)
}
