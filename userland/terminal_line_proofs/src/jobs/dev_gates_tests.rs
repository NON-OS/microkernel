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

//! The gates dev_refused.rs reads a `[CAP-DENY] syscall=` line by, held to
//! the table abi/syscalls.toml publishes, and the two lines it reads held to
//! the format strings the kernel writes them with.

use std::collections::BTreeMap;

use super::dev_gates::GATES;
use super::dev_words::WORDS;

const SYSCALLS: &str = include_str!("../../../../abi/syscalls.toml");
const CAPS: &str = include_str!("../../../../abi/caps.toml");
const DISPATCH: &str = include_str!("../../../../src/syscall/contract/dispatch.rs");
const SEND_CAPS: &str = include_str!("../../../../src/syscall/microkernel/ipc/send_caps.rs");

/// The bit of each capability, by the CamelCase name syscalls.toml uses.
fn cap_bits() -> BTreeMap<String, u64> {
    let mut bits = BTreeMap::new();
    let body = CAPS.split("\n[bits]\n").nth(1).unwrap().split("\n[").next().unwrap();
    for line in body.lines() {
        let Some((name, value)) = line.split_once('=') else { continue };
        let camel: String = name
            .trim()
            .split('_')
            .map(|w| {
                let w = w.to_ascii_lowercase();
                let (first, rest) = w.split_at(1);
                if matches!(w.as_str(), "io" | "ipc") {
                    w.to_ascii_uppercase()
                } else {
                    first.to_ascii_uppercase() + rest
                }
            })
            .collect();
        let hex = value.trim().trim_start_matches("0x").replace('_', "");
        bits.insert(camel, u64::from_str_radix(&hex, 16).unwrap());
    }
    bits
}

/// Each published call: (number, its `caps`, whether they are `caps_any`).
fn published() -> Vec<(u64, Vec<String>, bool)> {
    let mut calls = Vec::new();
    for block in SYSCALLS.split("\n[desc.").skip(1) {
        let field = |key: &str| {
            block.lines().find_map(|l| {
                let (k, v) = l.split_once('=')?;
                (k.trim() == key).then(|| v.trim().to_string())
            })
        };
        let nr = field("nr").unwrap();
        let nr = u64::from_str_radix(nr.trim_start_matches("0x"), 16).unwrap();
        let (list, any) = match field("caps") {
            Some(l) => (l, false),
            None => (field("caps_any").unwrap(), true),
        };
        let names = list
            .trim_matches(|c| c == '[' || c == ']')
            .split(',')
            .map(|n| n.trim().trim_matches('"').to_string())
            .filter(|n| !n.is_empty())
            .collect();
        calls.push((nr, names, any));
    }
    calls
}

fn grantable() -> u64 {
    WORDS.iter().fold(0, |all, (_, b)| all | b)
}

#[test]
fn the_gates_are_the_published_ones_a_person_may_grant_a_part_of() {
    let bits = cap_bits();
    assert_eq!(bits.len(), 52, "abi/caps.toml names 52 capabilities");
    let calls = published();
    assert!(calls.len() >= 200, "{} calls read from abi/syscalls.toml", calls.len());
    let mut want = Vec::new();
    for (nr, names, any) in &calls {
        let mask = names
            .iter()
            .filter(|n| *n != "valid_token")
            .map(|n| *bits.get(n).unwrap_or_else(|| panic!("no bit for {n}")))
            .fold(0, |all, b| all | b);
        if *any {
            // An any-of gate cannot be said as what was lacked; none is grantable.
            assert_eq!(mask & grantable(), 0, "{nr:#x} gates any of {names:?}");
        } else if mask & grantable() != 0 {
            want.push((*nr, mask));
        }
    }
    want.sort();
    let mut have = GATES.to_vec();
    have.sort();
    assert_eq!(have, want);
    assert!(have.len() >= 50, "{} gates", have.len());
}

#[test]
fn the_lines_read_are_the_ones_the_kernel_writes() {
    assert!(
        DISPATCH.contains(r#""[CAP-DENY] pid={} syscall={:?}({})", pid, number, number as u64"#)
    );
    assert!(SEND_CAPS.contains(r#""[CAP-DENY] pid={} ipc to {} needs caps {:#x}, holds {:#x}","#));
}
