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
//! A lab kernel's lab, as its profile names it (build_lab_nic.rs).

use std::env;

/*
 * The lab itself, the lab card's own address and the networks net.raw may
 * send to (NONOS_LAB_ADDR, NONOS_LAB_NETS), is fixed the same way: compiled
 * into the kernel, which hands it to net.raw as its arguments at spawn. Only
 * digits, dots, slashes and commas go through, so the constants are plain
 * strings; net.raw reads them strictly and opens nothing on a malformed lab.
 */
pub(crate) fn lab_setting(key: &str) -> String {
    println!("cargo:rerun-if-env-changed={key}");
    let Ok(value) = env::var(key) else {
        panic!("nonos-lab-raw-net needs {key}: the lab card's address and its networks are fixed when the kernel is built");
    };
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit() || b"./,".contains(&b)) {
        panic!("{key}={value:?} is not an address or a list of networks");
    }
    value
}
