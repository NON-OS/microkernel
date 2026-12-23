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

//! VT-d bring-up read as text: each function's starting ranges come from
//! the boot pass's record before firmware's, keyed as the pass keys it.

const ASSIGN: &str = include_str!("../../../../src/arch/x86_64/iommu/unit/bringup/assign.rs");

#[test]
fn bring_up_starts_each_function_as_the_boot_pass_left_it() {
    let text: String = ASSIGN.chars().filter(|c| !c.is_whitespace()).collect();
    for needle in [
        "letkey=(0,dev.bus,(dev.device<<3)|dev.function);",
        "let(owned,n)=owner_ranges(key);",
        "ranges_for(pass_blocked(key),&owned[..n],&firmware)",
    ] {
        assert!(text.contains(needle), "{needle}");
    }
    let picked = text.find("ranges_for(pass_blocked").expect("pick");
    let filtered = text.find("ranges.retain(").expect("filter");
    assert!(picked < filtered, "the usable-RAM filter applies to the pass's ranges too");
    assert_eq!(text.matches("ranges=").count(), 0, "never replaced after it is chosen");
    assert_eq!(text.matches("letmutranges").count(), 1, "and chosen once");
}
