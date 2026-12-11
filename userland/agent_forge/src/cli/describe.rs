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

//! An event as a line a person reads: its kind, then its fields, each hash
//! as its first eight hex digits.

use agent_graph::event::{Event, Spent};
use agent_graph::hash::hex;

fn h(hash: &[u8; 32]) -> String {
    String::from_utf8_lossy(&hex(hash)[..16]).into_owned()
}

pub fn describe(e: &Event) -> String {
    match e {
        Event::Sealed { root } => format!("sealed root={}", h(root)),
        Event::Approved { root, key } => format!("approved root={} key={}", h(root), h(key)),
        Event::Ready => "ready".into(),
        Event::Attempt { base, box_hash } => format!("attempt base={} box={}", h(base), h(box_hash)),
        Event::Refused { what, path } => format!("refused {what:?} {}", String::from_utf8_lossy(path)),
        Event::Tested { tree, sealed_passed, sealed_failed, added_passed, added_failed } => format!(
            "tested tree={} sealed {sealed_passed} passed {sealed_failed} failed, added {added_passed} passed {added_failed} failed",
            h(tree)
        ),
        Event::Reviewed { diff, verdict } => format!("reviewed diff={} {verdict:?}", h(diff)),
        Event::Merged { tree } => format!("merged tree={}", h(tree)),
        Event::Rewound { tree, why } => format!("rewound to={} {why:?}", h(tree)),
        Event::Repeat { diff } => format!("repeat diff={}", h(diff)),
        Event::Exhausted { spent: Spent::Loop } => "exhausted by the loop guard".into(),
        Event::Exhausted { spent: Spent::Unit(u) } => format!("exhausted {}", String::from_utf8_lossy(u.word())),
        Event::Blocked { dep } => format!("blocked by task {dep}"),
        Event::Spend { amount, recipient, granted } => {
            format!("spend {amount} to {} {}", h(recipient), if *granted { "granted" } else { "refused" })
        }
        Event::Used { tokens, wall_ms } => format!("used {tokens} tokens {wall_ms} ms"),
        Event::Example { hash } => format!("example {}", h(hash)),
        Event::Shipped { tree, package } => format!("shipped tree={} package={}", h(tree), h(package)),
    }
}
