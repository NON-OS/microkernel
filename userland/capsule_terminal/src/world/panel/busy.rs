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

//! The panel's busiest capsules: those that sent and received the most
//! IPC over the last span, a capsule new since then counted from zero.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::world::reading::Reading;

/// How many are listed.
const BUSIEST: usize = 4;

/// The widest name shown; `driver.virtio_net0` and its like fit whole.
const NAME_W: usize = 20;

pub fn busiest(now: &Reading, then: &Reading, span: u64, out: &mut Vec<String>) {
    let mut list: Vec<(u64, &[u8])> = now
        .capsules
        .iter()
        .map(|c| {
            let was = then.capsules.iter().find(|b| b.pid == c.pid).map_or(0, |b| b.rx + b.tx);
            ((c.rx + c.tx).saturating_sub(was) * 1000 / span, c.name())
        })
        .filter(|(rate, _)| *rate > 0)
        .collect();
    list.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(b.1)));
    for (rate, name) in list.iter().take(BUSIEST) {
        // A long name is cut, never run into its rate.
        let name = String::from_utf8_lossy(&name[..name.len().min(NAME_W)]);
        out.push(format!("  {name:<w$} {rate:>5} /s", w = NAME_W));
    }
    if list.is_empty() {
        out.push(String::from("  all quiet"));
    }
}
