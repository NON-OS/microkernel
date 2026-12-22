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

//! The capability word the kernel mirror of About, net.core and Settings
//! asks for at spawn names every bit its signed manifest requires
//! (Capsule.mk CAPSULE_REQUIRED_CAPS), so the two say the same thing: the
//! install word is the manifest's required bits either way.

use crate::capabilities::Capability;

const ABOUT_MK: &str = include_str!("../../../../capsule_about/Capsule.mk");
const NET_CORE_MK: &str = include_str!("../../../../capsule_net_core/Capsule.mk");
const SETTINGS_MK: &str = include_str!("../../../../capsule_settings/Capsule.mk");
const ABOUT: &str = include_str!("../../../../../src/userspace/capsule_about/spawn.rs");
const NET_CORE: &str = include_str!("../../../../../src/userspace/capsule_net_core/spawn.rs");
const SETTINGS: &str = include_str!("../../../../../src/userspace/capsule_settings/spawn.rs");

fn required(mk: &str) -> u64 {
    let line = mk.lines().find(|l| l.starts_with("CAPSULE_REQUIRED_CAPS")).expect("a word");
    let word = line.split(":=").nth(1).map(str::trim).unwrap_or("");
    u64::from_str_radix(word.strip_prefix("0x").expect("hex"), 16).expect("a word")
}

/// The bits every `Capability::Name.bit()` in `expr` names.
fn named(expr: &str) -> u64 {
    Capability::ALL
        .iter()
        .filter(|c| expr.contains(&format!("Capability::{c:?}.bit()")))
        .fold(0, |m, c| m | c.bit())
}

/// Each expression from `marker` to the first `end` after it.
fn exprs<'a>(src: &'a str, marker: &str, end: &str) -> Vec<&'a str> {
    src.match_indices(marker)
        .map(|(at, _)| {
            let rest = &src[at..];
            &rest[..rest.find(end).expect("its end")]
        })
        .collect()
}

#[test]
fn about_asks_for_its_manifest_word_at_both_spawns() {
    let asks = exprs(ABOUT, "requested_caps:", "),\n");
    assert_eq!(asks.len(), 2, "the capsule and its instance");
    for ask in asks {
        assert_eq!(required(ABOUT_MK) & !named(ask), 0, "{ask}");
    }
}

#[test]
fn net_core_asks_for_its_manifest_word() {
    let asks = exprs(NET_CORE, "requested_caps:", "debug_tag");
    assert_eq!(asks.len(), 1);
    assert_eq!(required(NET_CORE_MK) & !named(asks[0]), 0, "{}", asks[0]);
}

#[test]
fn settings_asks_for_its_manifest_word() {
    let word = exprs(SETTINGS, "const SETTINGS_CAPS: u64 =", ";");
    assert_eq!(word.len(), 1);
    assert_eq!(required(SETTINGS_MK) & !named(word[0]), 0, "{}", word[0]);
    assert_eq!(SETTINGS.matches("requested_caps: SETTINGS_CAPS").count(), 2);
}
