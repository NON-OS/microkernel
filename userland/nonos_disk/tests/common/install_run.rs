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

//! An install stepped as an installer steps it.

use nonos_disk::{Install, InstallProgress, InstallTarget, Receipt, ToolsSource, WriteError};

/// `install` stepped to its receipt, or its first error.
pub fn run<'a, T: InstallTarget>(
    install: &mut Install<'a, T>,
    source: &mut dyn ToolsSource,
) -> Result<Box<Receipt<'a>>, WriteError> {
    for _ in 0..1_000_000 {
        if let InstallProgress::Done(r) = install.step(source, 1 << 22)? {
            return Ok(r);
        }
    }
    panic!("the install never ended")
}
