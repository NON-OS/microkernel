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

//! The vendor firmware the card runs (PSP, SMU, CP, RLC, SDMA, MES and the
//! rest). A blob is loaded only when its SHA-256 is on the manifest under
//! the name asked for, and each one loaded is recorded for PCR 14 before
//! it reaches the card (row G8). Blobs come in as bytes the capsule read
//! from the image; nothing here can fetch one.

mod error;
mod manifest;
mod measure;

pub use error::{FirmwareRefusal, ManifestError};
pub use manifest::{Entry, Manifest, ENTRIES_MAX, NAME_MAX};
pub use measure::{measure, Record, EV_NONOS_FIRMWARE, PCR_FIRMWARE};
