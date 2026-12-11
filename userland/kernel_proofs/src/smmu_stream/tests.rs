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

use super::stream_rule::held_elsewhere;

/// Every placement of stream 7 among three domains, asked for each slot.
#[test]
fn a_stream_another_domain_holds_is_refused_and_its_own_is_not() {
    let lists: [&[u32]; 4] = [&[], &[7], &[3, 7], &[3]];
    for a in lists {
        for b in lists {
            for c in lists {
                let doms = [(0usize, a), (1, b), (2, c)];
                for at in 0..4 {
                    let want = doms.iter().any(|(i, s)| *i != at && s.contains(&7));
                    assert_eq!(held_elsewhere(doms, at, 7), want, "{a:?} {b:?} {c:?} at {at}");
                }
            }
        }
    }
}

#[test]
fn attach_asks_before_it_adds_and_detach_touches_only_its_own_stream() {
    let src = include_str!("../../../../src/arch/aarch64/iommu/smmu/backend/devices.rs");
    let at = |s: &str| src.find(s).unwrap_or(usize::MAX);
    assert!(at("if held_elsewhere(held, at, sid) {") < at("if !d.add(sid) {"));
    let detach = at("pub fn detach_device(");
    let own = src[detach.min(src.len())..].find("if !d.holds(sid) {").map(|o| o + detach);
    let abort = src[detach.min(src.len())..].find("ste::abort()").map(|o| o + detach);
    assert!(own.is_some() && own < abort, "detach writes abort only for a stream it holds");
}
