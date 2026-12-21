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

#[test]
fn the_kept_disk_carries_the_tools_partition_its_table_names() {
    let id = code(IDENTIFY);
    assert!(id.contains(&code("let tools = gpt::tools(&entries);")));
    assert!(id.contains(&code("let kept = || Found::Layout { places, tools, boot };")));
    let pass = code(SELECT);
    let arms = [
        "Found::Layout { places, tools, boot: true } => return Ok(keep(backend, places, tools)),",
        "Found::Layout { places, tools, .. } if boot.is_none() => { return Ok(keep(backend, places, tools)) }",
        "Found::Layout { places, tools, .. } => { other.get_or_insert((backend, places, tools)); }",
    ];
    for arm in arms {
        assert!(pass.contains(&code(arm)), "{arm}");
    }
}
