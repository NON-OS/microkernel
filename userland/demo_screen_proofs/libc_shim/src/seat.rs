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

//! A worker seat with no threads on the host. Every spawn is refused, so a
//! job the terminal would hand a worker reports that it could not start; in a
//! scene that has workers the job runs whole before the spawn returns.

#[derive(Default)]
pub struct WorkerSeat;

impl WorkerSeat {
    pub const fn new() -> Self {
        WorkerSeat
    }

    pub fn busy(&self) -> bool {
        false
    }

    pub fn spawn(&self, job: fn(usize), arg: usize) -> Result<u32, i64> {
        if !crate::scene::get(|s| s.workers) {
            return Err(-38);
        }
        job(arg);
        Ok(1)
    }
}
