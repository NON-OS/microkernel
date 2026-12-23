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

//! The partitions, in the order they sit on the disk and in the table. The
//! tools partition is there only on a disk laid out with it.

use super::extent::Extent;
use super::plan::Layout;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Store,
    Plan,
    Data,
    Tools,
    Esp,
}

impl Region {
    pub const COUNT: usize = 5;
    pub const ALL: [Region; Region::COUNT] =
        [Region::Store, Region::Plan, Region::Data, Region::Tools, Region::Esp];

    /// Its place in `ALL`, where the identifiers of a disk keep its GUID.
    pub fn index(self) -> usize {
        match self {
            Region::Store => 0,
            Region::Plan => 1,
            Region::Data => 2,
            Region::Tools => 3,
            Region::Esp => 4,
        }
    }

    /// What it holds, in the words the screens use.
    pub fn what(self) -> &'static str {
        match self {
            Region::Store => "the store",
            Region::Plan => "the disk plan",
            Region::Data => "the data volume",
            Region::Tools => "the toolchains",
            Region::Esp => "the boot partition",
        }
    }
}

impl Layout {
    /// Where `region` lies, `None` for a tools partition this disk has not.
    pub fn extent(&self, region: Region) -> Option<Extent> {
        match region {
            Region::Store => Some(self.store),
            Region::Plan => Some(self.plan),
            Region::Data => Some(self.data),
            Region::Tools => self.tools,
            Region::Esp => Some(self.esp),
        }
    }

    /// The partitions this disk has, in disk order, with where each lies.
    pub fn regions(&self) -> impl Iterator<Item = (Region, Extent)> + '_ {
        Region::ALL.into_iter().filter_map(|r| Some((r, self.extent(r)?)))
    }
}
