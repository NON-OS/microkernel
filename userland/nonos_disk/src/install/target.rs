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

//! What an install asks of the system it runs on about its target.

use crate::image::NonosImage;
use crate::sink::BlockSink;
use crate::tools::ToolsRefusal;
use crate::writer::WriteError;

/// The disk an install writes, as the installer found it when the person
/// chose it.
pub trait InstallTarget {
    /// The device written: every write of the install goes here.
    fn sink(&mut self) -> &mut dyn BlockSink;
    /// The tools gate for this target and the kernel file of `image`.
    fn tools_gate(&mut self, image: &NonosImage<'_>) -> Result<(), ToolsRefusal>;
    /// The checks of the scan made again: the driver names the same part,
    /// and the disk is not one this boot runs from. Asked only while the
    /// disk holds what it held at the scan, since asking which disk this
    /// boot runs from may choose one with NONOS sectors.
    fn check_disk(&mut self) -> Result<(), WriteError>;
    /// The `fingerprint` taken when the disk was scanned.
    fn print(&self) -> [u8; 32];
}
