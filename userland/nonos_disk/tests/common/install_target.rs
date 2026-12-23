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

//! The target of an install as an installer hands it over: a disk, the
//! gate answers the kernel would give, the scan checks, and the print the
//! scan took of the disk.

use nonos_disk::{fingerprint, BlockSink, InstallTarget, NonosImage, ToolsRefusal, WriteError};

pub struct TestTarget<S> {
    pub disk: S,
    /// The gate answers, the first first; past the last, a pass.
    pub gates: Vec<Result<(), ToolsRefusal>>,
    /// Gates asked so far.
    pub asked: usize,
    pub check: Result<(), WriteError>,
    /// Scan checks asked so far.
    pub checks: usize,
    pub print: [u8; 32],
}

/// `disk` as the scan found it.
pub fn target<S: BlockSink>(mut disk: S) -> TestTarget<S> {
    let total = disk.capacity_sectors().expect("a size");
    let print = fingerprint(&mut disk, total).expect("a print");
    TestTarget { disk, gates: Vec::new(), asked: 0, check: Ok(()), checks: 0, print }
}

impl<S: BlockSink> InstallTarget for TestTarget<S> {
    fn sink(&mut self) -> &mut dyn BlockSink {
        &mut self.disk
    }
    fn tools_gate(&mut self, _: &NonosImage<'_>) -> Result<(), ToolsRefusal> {
        self.asked += 1;
        self.gates.get(self.asked - 1).copied().unwrap_or(Ok(()))
    }
    fn check_disk(&mut self) -> Result<(), WriteError> {
        self.checks += 1;
        self.check
    }
    fn print(&self) -> [u8; 32] {
        self.print
    }
}
