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

//! The run role of the Linux personality reaches the keyring, which holds
//! the key of the home it keeps, and no other role does. The rights each
//! role asks for are read from the kernel's own table, and each is within
//! the capsule's manifest, or the start is refused.

use crate::capabilities::{bit_of, Capability};
use crate::service_policy::caps_admit;

use super::foreign_fronts::{personality, served};
use super::linux_roles::{INSTALL, KEEP, RUN, TERMINAL};

const MANIFEST: &str = include_str!("../../../capsule_linux/Capsule.mk");

fn word(key: &str) -> u64 {
    let line = MANIFEST.lines().find(|l| l.starts_with(key)).expect(key);
    let hex = line.split(":=").nth(1).expect("a value").trim();
    u64::from_str_radix(hex.trim_start_matches("0x"), 16).expect("hex")
}

#[test]
fn the_run_role_alone_reaches_the_keyring() {
    let [(name, required, _), _] = served("keyring", "endpoint.4294967298");
    for role in [&INSTALL, &KEEP, &RUN, &TERMINAL] {
        let held = personality() | role.extra_caps;
        assert_eq!(caps_admit(name, required, held), role.name == "app.linux.run", "{}", role.name);
    }
}

#[test]
fn each_role_asks_within_the_manifest() {
    let (optional, ceiling) = (word("CAPSULE_OPTIONAL_CAPS"), word("CAPSULE_CAPS_CEILING"));
    let mut asked = 0;
    for role in [&INSTALL, &KEEP, &RUN, &TERMINAL] {
        assert_eq!(role.extra_caps & !(optional & ceiling), 0, "{}", role.name);
        asked |= role.extra_caps;
    }
    assert_eq!(asked, optional, "nothing optional that no role asks for");
    assert_eq!(RUN.extra_caps, bit_of(Capability::Keyring));
}
