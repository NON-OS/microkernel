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

//! An install ready to start: the device, the plan for it, and what the
//! store carries, made when the disk was chosen, so the confirm screen
//! shows what the write will do and the write does what it showed.

use nonos_blk_client::TargetDisk;
use nonos_disk::{Carried, Planned};

pub struct Prepared {
    /// The disk as the person chose it from the scan.
    pub target: TargetDisk,
    /// The plan, and the toolchains it copies or why none.
    pub planned: Planned<'static>,
    pub carried: Carried,
}
