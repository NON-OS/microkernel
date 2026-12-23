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

//! A stick with no tools partition: the kernel lists nothing.

use nonos_disk::{Listed, ToolsSource};

pub struct NoStick;

impl ToolsSource for NoStick {
    fn listed(&mut self, _: u64) -> Result<Option<Listed>, i64> {
        Ok(None)
    }
    fn read(&mut self, _: u64, _: u64, _: &mut [u8]) -> Result<(), i64> {
        Err(-5)
    }
}
