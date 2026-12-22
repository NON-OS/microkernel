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

//! Any bytes as AML blocks, handed to the power readers: the `\_Sx` sleep
//! package, the power device classes and the thermal zone count never
//! panic, a sleep type fits its three bits, no state past S5 is found, and
//! the readers over many blocks agree with the one-block readers.

#![no_main]

use acpi_aml_proofs::arch::x86_64::acpi::aml::{power_devices, sleep_obj, thermal_zones};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    for state in 0..8u8 {
        let found = sleep_obj::find_sleep_package(data, state);
        if let Some(p) = found {
            assert!(state <= 5, "a sleep package for S{state}");
            assert!(p.slp_typ_a <= 7 && p.slp_typ_b <= 7, "{p:?} past three bits");
        }
        let empty: &[u8] = &[];
        assert_eq!(sleep_obj::find_in_blocks([empty, data], state), found);
    }
    let devices = power_devices::classify(data);
    assert_eq!(power_devices::classify_blocks([data, data]), devices);
    let zones = thermal_zones::count(data);
    assert!(zones <= 64, "{zones} zones");
    assert_eq!(thermal_zones::count_blocks([data, data]), (2 * zones).min(64));
});
