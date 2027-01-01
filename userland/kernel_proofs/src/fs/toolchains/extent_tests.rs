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

//! The tools partition the table of the kept disk names travels with the
//! disk the kernel keeps, read out of the kernel source.

use crate::proofs_8::transport_takeover::text::code;

const IDENTIFY: &str = include_str!("../../../../../src/hardware/block_device/identify.rs");
const SELECT: &str = include_str!("../../../../../src/hardware/block_device/select.rs");
const ROW: &str = include_str!("../../../../../src/hardware/block_device/boot_row.rs");
const RULE: &str = include_str!("../../../../../src/hardware/block_device/boot_row_rule.rs");
const WALK: &str = include_str!("../../../../../src/hardware/block_device/boot_loop.rs");
const STEPS: &str = include_str!("../../../../../src/hardware/block_device/boot_walk_rule.rs");

#[test]
fn the_kept_disk_carries_the_tools_partition_its_table_names() {
    let id = code(IDENTIFY);
    assert!(id.contains(&code("let tools = gpt::tools(&entries);")));
    assert!(id.contains(&code("let kept = || Found::Layout { places, tools, boot };")));
    let arms = [
        (ROW, "(Found::Layout { places, tools, boot }, _) => { Asked::Layout { names_b: boot, at: (places, tools) } }"),
        (RULE, "Asked::Layout { names_b, at } if names_b || !b_named => RowClass::Keep(at),"),
        (RULE, "Asked::Layout { at, .. } => RowClass::Other(at),"),
        (STEPS, "RowClass::Keep(p) => return Step::Match(b, p),"),
        (STEPS, "RowClass::Other(p) => { other.get_or_insert((b, p)); }"),
        (WALK, "Step::Match(b, (p, t)) => Outcome::Match((b, p, t)),"),
        (SELECT, "Outcome::Match(l) => decide(l, partition().is_some()),"),
    ];
    for (text, arm) in arms {
        assert!(code(text).contains(&code(arm)), "{arm}");
    }
}
