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

//! `Process`: a pid and name with an optional PCB, and accessors that read
//! state and details through the PCB.

extern crate alloc;

use alloc::string::String;
use alloc::sync::Arc;

use super::core::ProcessControlBlock;

#[derive(Clone)]
pub struct Process {
    pub pid: u32,
    pub name: String,
    pub(crate) pcb: Option<Arc<ProcessControlBlock>>,
}

impl Process {
    #[inline]
    pub fn new(pid: u32, name: String, pcb: Option<Arc<ProcessControlBlock>>) -> Self {
        Self { pid, name, pcb }
    }

    #[inline]
    pub fn pid(&self) -> u32 {
        self.pid
    }

    #[inline]
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn state(&self) -> super::core::ProcessState {
        self.pcb.as_ref().map_or(super::core::ProcessState::Ready, |pcb| pcb.state.lock().clone())
    }

    pub fn priority(&self) -> Option<super::core::types::Priority> {
        self.pcb.as_ref().map(|pcb| pcb.priority.lock().clone())
    }
}
