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

//! The drive generation (data_drive/generation.rs): it moves on every keep
//! and every drop, and the end of a walk asks the disk itself, unpaced.

const GEN: &str = include_str!("../../../../src/hardware/block_device/data_drive/generation.rs");
const MOD: &str = include_str!("../../../../src/hardware/block_device/data_drive/mod.rs");
const PASS: &str = include_str!("../../../../src/hardware/block_device/data_drive/pass.rs");

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("{head} is gone"));
    let rest = &src[at..];
    &rest[..rest.find("\n}\n").map_or(rest.len(), |e| e + 2)]
}

#[test]
fn a_drop_moves_the_generation() {
    let drop = body(MOD, "pub(super) fn drop_role(");
    assert!(drop.contains("generation::bump(role);"));
}

#[test]
fn a_keep_moves_the_generation_with_the_header() {
    let kept = PASS.find("Offer::Kept => {").expect("the keep arm");
    let arm = &PASS[kept..kept + PASS[kept..].find("}\n").expect("arm end")];
    let header = arm.find("HEADERS.lock()").expect("header kept");
    let bump = arm.find("super::generation::bump(role);").expect("bumped");
    assert!(header < bump, "the count moved before the header it names was kept");
}

#[test]
fn still_kept_reads_the_disk_unpaced_and_asks_the_count_twice() {
    let f = body(GEN, "pub(crate) fn still_kept(");
    assert!(!f.contains("CHECKED_MS") && !f.contains("PASS_EVERY_MS"), "the walk's end is paced");
    let first = f.find("generation(role) != Some(at)").expect("count first");
    let read = f.find("read_on(disk, 0, &mut first)").expect("disk read");
    let cmp = f.find("first[..] != header[..512]").expect("compare");
    let drop = f.find("drop_role(role);").expect("drop on change");
    let last = f.rfind("generation(role) == Some(at)").expect("count last");
    assert!(first < read && read < cmp && cmp < drop && drop < last);
}

#[test]
fn only_the_two_roles_have_a_count() {
    let f = body(GEN, "fn slot(");
    assert!(f.contains("1 | 2 => Some(&GENERATION[usize::from(role) - 1]),") && f.contains("_ => None,"));
}
