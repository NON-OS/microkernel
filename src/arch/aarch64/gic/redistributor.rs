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

//! The GICv3 redistributor (GICR_*): one frame per CPU holding its SGI and
//! PPI state, LPI tables and wake state, found for the calling CPU.

mod affinity;
mod config;
mod constants;
mod device;
mod enable;
mod find;
mod group;
mod init;
mod lpis;
mod pending;
mod priority;
mod registers;
mod wake;

pub use device::GicRedistributor;
pub(in crate::arch::aarch64::gic) use find::for_this_cpu;
