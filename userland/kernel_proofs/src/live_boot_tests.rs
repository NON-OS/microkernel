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

//! MkTpmOwner's SEAL runs only on a live boot (`blockfs_volume::live`).
//! An install boot never opens the machine volume, so an answer set only
//! when the volume opens refuses the installer's SEAL on a live stick with
//! EPERM (under QEMU with nonos-qemu --stick: "The TPM was not taken over
//! (-1, steps done 0x0)"). The answer is read from the plan by whoever asks
//! first, by one rule the volume's open shares. The rule and
//! its latch are run here as the kernel has them; the wiring is held to its
//! source.

#[path = "../../../src/fs/blockfs_volume/live_rule.rs"]
mod live_rule;

use live_rule::{live_rule, Latch, PlanRead};

const LIVE: &str = include_str!("../../../src/fs/blockfs_volume/live.rs");
const OPEN: &str = include_str!("../../../src/fs/blockfs_volume/open_machine.rs");

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = &src[src.find(head).expect(head)..];
    &at[..at.find("\n}").expect("end of fn")]
}

#[test]
fn every_plan_read_has_its_answer() {
    assert_eq!(live_rule(PlanRead::Plan { empty_volume: true }), Some(true), "a live stick's plan");
    assert_eq!(live_rule(PlanRead::Plan { empty_volume: false }), Some(false), "an installed disk's plan");
    assert_eq!(live_rule(PlanRead::NoPlan), Some(true));
    assert_eq!(live_rule(PlanRead::DeadWithStoreCopy), Some(true));
    assert_eq!(live_rule(PlanRead::Unknown), None, "a disk not ready decides nothing");
}

#[test]
fn the_first_definite_answer_stands_and_a_late_write_does_not_change_it() {
    let latch = Latch::new();
    assert_eq!(latch.get(), None);
    latch.decide(live_rule(PlanRead::Unknown));
    assert_eq!(latch.get(), None, "not ready: asked again");
    latch.decide(live_rule(PlanRead::Plan { empty_volume: true }));
    assert_eq!(latch.get(), Some(true));
    latch.decide(live_rule(PlanRead::Plan { empty_volume: false }));
    assert_eq!(latch.get(), Some(true), "a plan written later reads installed: the boot stays live");

    let installed = Latch::new();
    installed.decide(live_rule(PlanRead::Plan { empty_volume: false }));
    installed.decide(live_rule(PlanRead::NoPlan));
    assert_eq!(installed.get(), Some(false), "a plan wiped later does not make an installed boot live");
}

#[test]
fn the_first_to_ask_reads_the_plan_when_the_volume_never_opened() {
    let live = body(LIVE, "pub fn live() -> bool {");
    assert!(live.contains("if ANSWER.get().is_none() {"), "{live}");
    assert!(live.contains("decide(&read_plan());"), "{live}");
    assert!(live.ends_with("ANSWER.get() == Some(true)"), "{live}");
    let classify = body(LIVE, "fn classify(");
    assert!(classify.contains("Ok(plan) => PlanRead::Plan { empty_volume: plan.is_live() },"), "{classify}");
    assert!(classify.contains("Err(VolumeError::Plan(PlanError::NoPlan)) => PlanRead::NoPlan,"), "{classify}");
    assert!(classify.contains("store_copy::present()"), "{classify}");
    assert!(classify.contains("Err(_) => PlanRead::Unknown,"), "{classify}");
}

#[test]
fn the_volumes_open_decides_by_the_same_rule_before_it_opens_anything() {
    let open = body(OPEN, "pub fn open_machine_volume()");
    let read = open.find("let read = read_plan();").expect("the plan is read once");
    let decide = open.find("super::live::decide(&read);").expect("and decides");
    let first_open = open.find("open_session_volume(").expect("a volume opens");
    assert!(read < decide && decide < first_open, "{open}");
    assert!(!OPEN.contains("mark_live"), "no second way to set the answer");
}
