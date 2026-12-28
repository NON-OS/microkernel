// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

#[path = "../../../nonos-bootloader/src/loader/file/device_kind.rs"]
pub mod device_kind;

pub use device_kind::BootDevice;

#[path = "../../../nonos-bootloader/src/loader/file/reading_line.rs"]
pub mod reading_line;

#[path = "../../../nonos-bootloader/src/loader/file/volume_rule.rs"]
pub mod volume_rule;
