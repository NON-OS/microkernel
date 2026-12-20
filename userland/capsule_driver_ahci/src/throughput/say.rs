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
use crate::error::{reason, AhciError};
use crate::log::Line;

pub fn read(bytes: u64, ms: u64, plan: &Plan, lba_size: u32) {
    let mut line = Line::new();
    line.text(b"throughput: read ").num(bytes >> 20).text(b" MiB in ").num(ms).text(b" ms, ");
    match mb_per_s(bytes, ms) {
        Some(rate) => line.num(rate).text(b" MB/s"),
        None => line.text(b"too short to time"),
    };
    line.text(b", ").num(plan.command_bytes(lba_size) >> 10);
    line.text(b" KiB a command, one in flight").send();
}

pub fn failed(command: u64, e: AhciError) {
    let mut line = Line::new();
    line.text(b"throughput: command ").num(command).text(b" failed: ");
    line.text(reason(e).as_bytes()).send();
}

pub fn no_disk() {
    Line::new().text(b"throughput: no disk served, nothing read").send();
}

pub fn no_clock() {
    Line::new().text(b"throughput: the uptime clock failed, no rate").send();
}
