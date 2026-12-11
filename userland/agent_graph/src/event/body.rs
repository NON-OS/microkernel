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

//! The body bytes of an event, big-endian, in the layout of section 5 table.

use alloc::vec::Vec;

use super::kind::Event;

pub fn body(e: &Event) -> Vec<u8> {
    let mut out = Vec::new();
    match e {
        Event::Sealed { root } => out.extend_from_slice(root),
        Event::Approved { root, key } => [root, key].iter().for_each(|h| out.extend_from_slice(*h)),
        Event::Ready => {}
        Event::Attempt { base, box_hash } => {
            [base, box_hash].iter().for_each(|h| out.extend_from_slice(*h))
        }
        Event::Refused { what, path } => {
            out.push(*what as u8);
            out.extend_from_slice(path);
        }
        Event::Tested { tree, sealed_passed, sealed_failed, added_passed, added_failed } => {
            out.extend_from_slice(tree);
            [sealed_passed, sealed_failed, added_passed, added_failed]
                .iter()
                .for_each(|n| out.extend_from_slice(&n.to_be_bytes()));
        }
        Event::Reviewed { diff, verdict } => {
            out.extend_from_slice(diff);
            out.push(*verdict as u8);
        }
        Event::Merged { tree } => out.extend_from_slice(tree),
        Event::Rewound { tree, why } => {
            out.extend_from_slice(tree);
            out.push(*why as u8);
        }
        Event::Repeat { diff } => out.extend_from_slice(diff),
        Event::Exhausted { spent } => out.push(spent.code()),
        Event::Blocked { dep } => out.extend_from_slice(&dep.to_be_bytes()),
        Event::Spend { amount, recipient, granted } => {
            out.extend_from_slice(&amount.to_be_bytes());
            out.extend_from_slice(recipient);
            out.push(if *granted { 1 } else { 2 });
        }
        Event::Used { tokens, wall_ms } => {
            out.extend_from_slice(&tokens.to_be_bytes());
            out.extend_from_slice(&wall_ms.to_be_bytes());
        }
        Event::Example { hash } => out.extend_from_slice(hash),
        Event::Shipped { tree, package } => {
            [tree, package].iter().for_each(|h| out.extend_from_slice(*h))
        }
    }
    out
}
