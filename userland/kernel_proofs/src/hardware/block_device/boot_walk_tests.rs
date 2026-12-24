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

//! The one walk for the boot disk, read out of the kernel source
//! (src/hardware/block_device/boot_loop.rs, boot_row.rs): it ends at the
//! first group or disk it cannot decide, never passes over a disk whose
//! read failed, and asks the groups in the order the block layer always
//! asked its rows.

use crate::proofs_8::transport_takeover::text::{between, code};

const WALK: &str = include_str!("../../../../../src/hardware/block_device/boot_loop.rs");
const ROW: &str = include_str!("../../../../../src/hardware/block_device/boot_row.rs");
const GROUPS: &str = include_str!("../../../../../src/hardware/block_device/boot_groups.rs");
const ORDER: &str = include_str!("../../../../../src/hardware/block_device/order.rs");

#[test]
fn an_undecided_group_ends_the_walk() {
    let walk = code(WALK);
    let arms = [
        "GroupClass::Skip => continue,",
        "GroupClass::Unknown { terminal: false } => return Outcome::Pending(None),",
        "GroupClass::Ask => {}",
    ];
    for arm in arms {
        assert!(walk.contains(&code(arm)), "{arm}");
    }
    let never = between(WALK, "GroupClass::Unknown { terminal: true } => {", "GroupClass::Ask");
    assert!(never.ends_with(&code("return Outcome::Off(told(why, &g, ended(i))); }")), "{never}");
    assert_eq!(walk.matches("continue").count(), 3, "another way past a group");
}

#[test]
fn a_departed_group_without_the_boot_disk_ends_the_walk() {
    let tail =
        between(WALK, "// A controller its driver served has left", "Outcome::NoBootDisk(other)");
    let want =
        "if census == Census::Departed { return Outcome::Off(told(Why::Departed, &g, None)); } }";
    assert!(tail.ends_with(&code(want)), "{tail}");
}

#[test]
fn the_asks_and_the_data_drive_rule_hold_for_every_group() {
    let walk = code(WALK);
    let at = |s: &str| walk.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    let usb = "let usb = boot.as_ref().map_or_else(from_usb, |b| b.usb);";
    assert!(at(usb) < at("if !asks(g.usb(), usb) { continue; }"));
    assert!(at("if !asks(g.usb(), usb) { continue; }") < at("let census = census(i, &g);"));
    assert!(code(GROUPS).contains(&code("self.name == \"driver.usb_msc0\"")));
}

#[test]
fn a_disk_that_could_not_be_read_is_never_taken_for_one_without_nonos() {
    let row = code(ROW);
    let at = "(_, Seen::At { got, plan, boot: named, .. }) => { \
              match got.err().or(plan.and_then(Result::err)) { Some(e) => Row::Unread(e), \
              None if named => Row::Empty, None => Row::NotIt, } }";
    assert!(row.contains(&code(at)), "a failed read passed over");
    assert!(row.contains(&code("(_, Seen::NoSize(e) | Seen::NoTable(_, e)) => Row::Unread(e),")));
    let not_it =
        "(_, Seen::TooSmall(_) | Seen::NotFiveTwelve(_) | Seen::Crossed(_)) => Row::NotIt,";
    assert!(row.contains(&code(not_it)));
    assert_eq!(row.matches("Row::NotIt").count(), 2, "another way to NotIt");
    let walk = code(WALK);
    assert!(
        walk.contains(&code("Row::Empty => return Outcome::Off(told(Why::NoPlaces, &g, None)),"))
    );
    assert!(walk.contains(&code("Row::NotIt => {}")));
}

#[test]
fn the_groups_come_in_the_order_the_rows_always_did() {
    let groups = code(GROUPS);
    let at = |s: &str| groups.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    assert!(at("0 => Some(one(\"driver.usb_msc0\"") < at("1 => Some(one(\"driver.nvme0\""));
    assert!(at("1 => Some(one(\"driver.nvme0\"") < at("2 => Some(one(\"driver.ahci0\""));
    assert!(at("_ if i < FIXED + wire => {") < at("let k = i.checked_sub(FIXED + wire)?;"));
    assert!(code(ORDER).contains(&code("[&USB_MSC, &NVME, &AHCI]")));
    assert!(code(ORDER).contains(&code(".chain(super::wire::rows()) .chain([row(&VIRTIO_BLK)])")));
}
