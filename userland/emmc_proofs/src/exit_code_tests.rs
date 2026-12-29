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

//! An embedded host with no card behind it is a controller with nothing to
//! serve (EXIT_EMPTY), as an AHCI host with no disk is, so the boot disk
//! walk passes over it and the census does not count it missing; any other
//! give-up stays a failure.

use nonos_libc::bringup::{EXIT_ABSENT, EXIT_EMPTY, EXIT_GAVE_UP};

use crate::emmc::error::EmmcError;
use crate::exit_code::exit_code;

#[test]
fn no_card_behind_the_host_is_empty_and_any_other_give_up_a_failure() {
    assert_eq!(exit_code(EXIT_GAVE_UP, Some(EmmcError::NoCard)), EXIT_EMPTY);
    for other in
        [EmmcError::CardBusy, EmmcError::HostReset, EmmcError::NotEmbedded, EmmcError::NoAdma]
    {
        assert_eq!(exit_code(EXIT_GAVE_UP, Some(other)), EXIT_GAVE_UP, "{other:?}");
    }
    assert_eq!(exit_code(EXIT_GAVE_UP, None), EXIT_GAVE_UP, "no attempt failed with a reason");
    assert_eq!(exit_code(EXIT_ABSENT, Some(EmmcError::NoCard)), EXIT_ABSENT, "no host is no host");
}

#[test]
fn the_driver_leaves_with_the_reason_its_last_attempt_gave() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../capsule_driver_sdhci/src");
    let main = std::fs::read_to_string(format!("{root}/main.rs")).unwrap();
    assert!(main.contains("served::bring_up(h, &mut last)"));
    assert!(main.contains("Err(code) => mk_exit(exit_code::exit_code(code, last)),"));
    let up = std::fs::read_to_string(format!("{root}/served/bring_up.rs")).unwrap();
    let set = up.find("*last = first;").expect("the reason kept");
    assert!(set < up.find("Err(first.map_or(\"no host\", emmc::reason))").unwrap());
}
