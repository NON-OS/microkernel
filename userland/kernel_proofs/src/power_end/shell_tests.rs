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

//! The desktop shell outwaits a power-off that works: the ACPI prepare and
//! the whole leave phase may pass before the CPUs stop, and only an answer
//! or a longer silence says the machine did not go.

const SEND: &str =
    include_str!("../../../../userland/capsule_desktop_shell/src/power_off_client/send.rs");
const PREPARE: &str =
    include_str!("../../../../userland/capsule_power/src/server/handlers/acpi_prepare.rs");
const LEAVE: &str = include_str!("../../../../src/hardware/block_device/leave/rule.rs");

fn ms(src: &str, name: &str) -> u64 {
    let at = src.find(&format!("const {name}: u64 = ")).unwrap_or_else(|| panic!("no {name}"));
    let digits = src[at..].split(['=', ';']).nth(1).unwrap();
    digits.trim().replace('_', "").parse().unwrap()
}

#[test]
fn the_shell_waits_longer_than_the_prepare_and_the_leave_phase() {
    let before_the_stop = ms(PREPARE, "WAIT_MS") + ms(LEAVE, "TOTAL_MS");
    assert!(ms(SEND, "TIMEOUT_MS") >= before_the_stop + 5_000);
}
