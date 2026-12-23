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

//! Any bytes as a GPIO controller's `_CRS` or device body: the window and
//! `_UID` readers never panic, keep no more windows than the record holds,
//! and keep only windows with a base and a length, each inside 32 bits.

#![no_main]

use acpi_aml_proofs::arch::x86_64::acpi::aml::gpio_enumerate::{gpio_crs, uid};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let ctl = gpio_crs(data);
    assert!(ctl.window_count <= ctl.windows.len(), "{} windows", ctl.window_count);
    for &(base, len) in &ctl.windows[..ctl.window_count] {
        assert!(base != 0 && len != 0, "window {base:#x}+{len:#x}");
        assert!(base <= u64::from(u32::MAX) && len <= u64::from(u32::MAX), "{base:#x}+{len:#x}");
    }
    let _ = uid(data);
});
