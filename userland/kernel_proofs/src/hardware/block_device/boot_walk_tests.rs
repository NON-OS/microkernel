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

//! What the walk for the boot disk is fed, read out of the kernel source
//! (src/hardware/block_device/boot_loop.rs, boot_row.rs): each group as
//! its census and driver say, each disk as identify saw it, an empty unit
//! only from a block-wire driver, in the order the block layer always
//! asked its rows. The walk itself is held in
//! boot_walk_rule_tests.rs.

use crate::proofs_8::transport_takeover::text::code;

const WALK: &str = include_str!("../../../../../src/hardware/block_device/boot_loop.rs");
const ROW: &str = include_str!("../../../../../src/hardware/block_device/boot_row.rs");
const GROUPS: &str = include_str!("../../../../../src/hardware/block_device/boot_groups.rs");
const ORDER: &str = include_str!("../../../../../src/hardware/block_device/order.rs");
const SAID: &str = include_str!("../../../../../src/hardware/block_device/said.rs");

#[test]
fn each_group_is_fed_as_its_census_and_driver_say() {
    let walk = code(WALK);
    let fed = [
        "let census = census(i, &g); let class = group_class(census, driver(i, &g));",
        "let rows = g.rows().filter(|&b| !super::data_drive::is_data_drive(b));",
        "let rows = rows.map(move |b| (b, row(b, boot, serving)));",
        "Group { at: (i, g), class, departed: census == Census::Departed, rows }",
        "Step::Off(why, (i, g)) => Outcome::Off(told(why, &g, ended(i, g.state.pid()))),",
    ];
    for f in fed {
        assert!(walk.contains(&code(f)), "{f}");
    }
    assert_eq!(walk.matches("walk_rule(").count(), 1, "another walk");
    assert_eq!(walk.matches("continue").count(), 0, "a group passed over outside the rule");
}

#[test]
fn the_asks_and_the_data_drive_rule_hold_for_every_group() {
    let walk = code(WALK);
    let at = |s: &str| walk.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    let usb = "let usb = boot.map_or_else(from_usb, |b| b.usb);";
    assert!(at(usb) < at(".filter(|(_, g)| asks(g.usb(), usb))"));
    assert!(at(".filter(|(_, g)| asks(g.usb(), usb))") < at("let census = census(i, &g);"));
    assert!(code(GROUPS).contains(&code("self.name == \"driver.usb_msc0\"")));
}

#[test]
fn each_disk_is_read_into_the_row_rule_as_identify_saw_it() {
    let row = code(ROW);
    let arms = [
        "(Found::Layout { places, tools, boot }, _) => { Asked::Layout { names_b: boot, at: (places, tools) } }",
        "(_, Seen::At { got, plan, boot, .. }) => match got.err().or(plan.and_then(Result::err)) { \
         Some(e) => Asked::SectorFailed { names_b: boot, e }, None => Asked::Whole { names_b: boot }, },",
        "(_, Seen::TooSmall(_) | Seen::NotFiveTwelve(_) | Seen::Crossed(_) | Seen::Unplaced(_)) => { Asked::NotFit }",
        "(_, Seen::NoSize(e)) => Asked::NoSize(e),",
        "(_, Seen::NoTable(_, e)) => Asked::NoTable(e),",
    ];
    for arm in arms {
        assert!(row.contains(&code(arm)), "{arm}");
    }
    assert!(row.contains(&code("row_of(a, boot.is_some(), serving)")));
    let walk = code(WALK);
    let serving = "let (state, at_start, wire) = (g.state, g.state.generation(), g.empty_final()); \
                   let serving = move || wire && state.is_alive() && state.generation() == at_start;";
    assert!(walk.contains(&code(serving)), "an empty unit judged on a driver that left");
}

#[test]
fn only_a_block_wire_driver_says_a_unit_is_empty_for_the_boot() {
    let groups = code(GROUPS);
    let rule = "pub(super) fn empty_final(&self) -> bool { self.wire.is_some() }";
    assert!(groups.contains(&code(rule)), "a stick still looked for taken for none");
    let one = "Group { name, state, built, when, one: Some(b), wire: None }";
    assert!(groups.contains(&code(one)), "the stick, NVMe, SATA or virtio-blk as block-wire");
    assert_eq!(groups.matches(&code("wire: Some(")).count(), 1, "another group as block-wire");
    assert!(groups.contains(&code("one: None, wire: Some(n),")));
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

#[test]
fn a_group_its_driver_cannot_answer_for_yet_says_the_search_it_reports() {
    // A stick its driver never found leaves the walk at the group, which
    // asks none of its disks; the search the driver reports is said there,
    // once per change and within the bound (said.rs), or it is never said.
    let walk = code(WALK);
    let at = |t: &str| walk.find(&code(t)).unwrap_or_else(|| panic!("no {t}"));
    let class = "let class = group_class(census, driver(i, &g));";
    let said = "if matches!(class, GroupClass::Unknown { terminal: false }) { \
                g.reporter().into_iter().for_each(super::said::report); }";
    assert!(at(class) < at(said) && at(said) < at("let rows = g.rows()"));
    let groups = code(GROUPS);
    assert!(groups.contains(&code("self.one.filter(|b| b.disk.report.is_some())")));
    let s = code(SAID);
    let report = "pub(super) fn report(b: Backend) { \
                  if let Some(report) = b.disk.report.and_then(|r| r()) { once(&REPORT, &report); } }";
    assert!(s.contains(&code(report)), "the report is said through the bound");
    assert!(
        s.contains(&code("once((b.disk.said)(b.key), line); report(b);")),
        "beside a disk line too"
    );
}
