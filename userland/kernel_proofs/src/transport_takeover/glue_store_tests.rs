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

//! A failed read of a killed caller never counts against the boot disk (L81c):
//! a head read that fails keeps nothing and fails nothing, so only a head
//! read whole and found to differ fails the disk for the boot.

use super::text::{between, code};

const KEEP: &str = include_str!("../../../../src/hardware/block_device/boot_keep.rs");
const COPY: &str = include_str!("../../../../src/hardware/block_device/store_copy/mod.rs");
const VERDICT: &str = include_str!("../../../../src/hardware/block_device/verdict.rs");
const CHECK: &str = include_str!("../../../../src/hardware/block_device/store_copy/check.rs");

#[test]
fn only_a_head_read_whole_fails_the_disk() {
    let arms = between(VERDICT, "match head() {", "pub(super) fn usable_of");
    let want = "match head() { Head::Agrees => Ok(Verdict::Agrees), Head::Differs => Ok(Verdict::Failed), \
                Head::ReadFailed(e) => Err(e), Head::NoRoom | Head::Unsteady => Err(E::DeviceFailure), } }";
    assert_eq!(arms, code(want), "a failed read fails the disk");
    assert_eq!(code(VERDICT).matches("Ok(Verdict::Failed)").count(), 2, "another way to fail it");
    assert!(!code(KEEP).contains("Verdict::Failed=>Ok") && !KEEP.contains("unwrap_or_default"));
    let copy = code(CHECK);
    assert!(copy.contains(&code(
        "head.try_reserve_exact(len).map_err(|_| BlockDeviceError::DeviceFailure)?;"
    )));
    assert!(
        !copy.contains(".to_vec()") && !code(KEEP).contains("vec!["),
        "an allocation that cannot fail"
    );
    for text in [COPY, CHECK] {
        assert!(!text.contains("check_against_disk"), "a second compare");
        assert!(!text.contains("FAILED_CHECKS"), "failures counted against the disk");
    }
}
