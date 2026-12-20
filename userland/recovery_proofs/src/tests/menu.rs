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

//! The loader side: key 5 is the Recovery line, the line boots the Recovery
//! mode, and that mode checks the kernel as Standard does and hands it the
//! Recovery flag. The key rule and the action arm sit in files that call
//! the firmware, so those two are read as text.

use super::entries::{index_of, Pick, ENTRIES};
use crate::handoff::types::flags;
use crate::menu::{MenuAction, SecurityMode};

const INPUT: &str = include_str!("../../../../nonos-bootloader/src/bootmenu/input.rs");
const LIST: &str = include_str!("../../../../nonos-bootloader/src/bootmenu/list.rs");
const ACTION: &str = include_str!("../../../../nonos-bootloader/src/entry/action.rs");
const PIPELINE: &str = include_str!("../../../../nonos-bootloader/src/entry/pipeline.rs");

#[test]
fn the_fifth_line_is_recovery_and_says_what_it_runs() {
    let line = &ENTRIES[4];
    assert!(line.action == Pick::Run(MenuAction::Recovery));
    assert_eq!(index_of(MenuAction::Recovery), 4);
    assert_eq!(line.label, b"Recovery");
    assert_eq!(line.about, b"A terminal and files. No network, no setup.");
    assert_eq!(line.spec, ENTRIES[0].spec, "the checks of the Standard line");
    let others = ENTRIES.iter().filter(|e| e.action == Pick::Run(MenuAction::Recovery));
    assert_eq!(others.count(), 1, "one Recovery line");
}

#[test]
fn a_digit_jumps_to_the_line_it_numbers() {
    assert!(INPUT.contains("Some(d @ '1'..='9') => Nav::Jump(d as usize - '1' as usize),"));
    assert!(LIST.contains("let num = [b'0', b'1' + i as u8];"), "line i shows 0 and i + 1");
}

#[test]
fn the_recovery_line_boots_the_recovery_mode() {
    let arm = ACTION.split("MenuAction::Recovery => {").nth(1).expect("the Recovery arm");
    let arm = arm.split('}').next().unwrap();
    assert!(arm.contains("Ok(SecurityMode::Recovery)"), "{arm}");
    assert!(PIPELINE.contains("install.profile = mode.handoff_flag();"));
}

#[test]
fn the_recovery_mode_checks_the_kernel_as_standard_and_hands_its_flag() {
    let (r, s) = (SecurityMode::Recovery, SecurityMode::Standard);
    assert_eq!(r.requires_signature(), s.requires_signature());
    assert_eq!(r.requires_tpm(), s.requires_tpm());
    assert_eq!(r.handoff_flag(), flags::PROFILE_RECOVERY);
    assert_eq!(r.handoff_flag().count_ones(), 1, "the Recovery flag and nothing else");
    assert_eq!(r.label(), "Recovery");
}
