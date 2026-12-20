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

//! The console lines of a throughput run: the rate, read off the serial log
//! of a booted image, or why there is none.

use super::plan::{mb_per_s, Plan};
use crate::error::{reason, NvmeError};
use crate::log::{emit, Line};

pub fn read(bytes: u64, ms: u64, plan: &Plan, lba_size: u32) {
    let mut line = Line::new();
    line.text(b"throughput: read ").dec(bytes >> 20).text(b" MiB in ").dec(ms).text(b" ms, ");
    match mb_per_s(bytes, ms) {
        Some(rate) => line.dec(rate).text(b" MB/s"),
        None => line.text(b"too short to time"),
    };
    line.text(b", ").dec(plan.command_bytes(lba_size) >> 10).text(b" KiB a command, one in flight");
    emit(&mut line);
}

pub fn failed(command: u64, e: NvmeError) {
    let mut line = Line::new();
    line.text(b"throughput: command ").dec(command).text(b" failed: ").text(reason(e).as_bytes());
    emit(&mut line);
}

pub fn no_queue() {
    emit(Line::new().text(b"throughput: no I/O queue, nothing read"));
}

pub fn no_clock() {
    emit(Line::new().text(b"throughput: the uptime clock failed, no rate"));
}
