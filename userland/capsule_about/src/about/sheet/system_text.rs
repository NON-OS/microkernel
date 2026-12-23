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

//! The numbers of the machine in words.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::words;
use crate::about::data::battery;
use crate::about::data::runtime::Runtime;
use crate::about::data::uptime::split_dhms;
use crate::about::format::{kib, load_q11};

/// Days are left out while there are none, seconds once there is an hour.
pub fn uptime(ms: u64) -> String {
    match split_dhms(ms) {
        (0, 0, m, s) => format!("{m} min {s} s"),
        (0, h, m, _) => format!("{h} h {m} min"),
        (d, h, m, _) => format!("{d} d {h} h {m} min"),
    }
}

pub fn count(r: &Runtime) -> String {
    r.capsules.to_string()
}

pub fn memory(r: &Runtime) -> String {
    let (mut used, mut all) = ([0u8; 24], [0u8; 24]);
    let used = words(kib(r.mem_used_kb, &mut used));
    format!("{used} of {}", words(kib(r.mem_total_kb, &mut all)))
}

pub fn load(r: &Runtime) -> String {
    let one = |q: &u64| {
        let mut buf = [0u8; 12];
        String::from(words(load_q11(*q, &mut buf)))
    };
    r.load.iter().map(one).collect::<Vec<_>>().join("  ")
}

pub fn display((w, h): (u32, u32)) -> String {
    format!("{w} x {h}")
}

/// The battery and the mains in one line, from the call the menubar makes.
pub fn power(rc: i64) -> String {
    let mut pct = [0u8; 4];
    let [charge, state, mains] = battery::rows(rc, &mut pct);
    let mut said = String::from(words(charge));
    if !state.is_empty() {
        said = format!("{said}, {}", words(state).to_ascii_lowercase());
    }
    match mains {
        b"Online" => format!("{said}, on mains"),
        b"Offline" => format!("{said}, off mains"),
        _ => said,
    }
}
