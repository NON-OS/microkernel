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

//! What the capsule decides without the kernel: from the bytes it was
//! handed to the lines it writes. Mounted by hwreport_proofs on the host.

pub mod args;
pub mod boot;
pub mod code;
pub mod drivers;
pub mod pci;
pub mod rate;
pub mod records;
pub mod save;
pub mod sent;
pub mod smbios;
