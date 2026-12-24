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

//! The `[errors]` table of abi/syscalls.toml and the kernel agree: every
//! errno the table names that the kernel defines (src/syscall/types/errnos,
//! and the microkernel's own constants) has the same value in both, and
//! every errno a capability call can answer (its handlers in
//! src/syscall/microkernel/capability) is in the table, so a toolchain that
//! reads only the table has a name for it.

use std::collections::BTreeMap;

const SYSCALLS: &str = include_str!("../../../../abi/syscalls.toml");
const POSIX: &str = include_str!("../../../../src/syscall/types/errnos/posix.rs");
const IO: &str = include_str!("../../../../src/syscall/types/errnos/io.rs");
const NET: &str = include_str!("../../../../src/syscall/types/errnos/net.rs");
const MICRO: &str = include_str!("../../../../src/syscall/microkernel/errnos.rs");
const CALLS: [&str; 6] = [
    include_str!("../../../../src/syscall/microkernel/capability/errno_of.rs"),
    include_str!("../../../../src/syscall/microkernel/capability/refusal.rs"),
    include_str!("../../../../src/syscall/microkernel/capability/endpoint.rs"),
    include_str!("../../../../src/syscall/microkernel/capability/objects.rs"),
    include_str!("../../../../src/syscall/microkernel/capability/message.rs"),
    include_str!("../../../../src/syscall/microkernel/capability/handlers.rs"),
];

/// Answered by a capability call and not in the table: the std of the
/// toolchain (toolchain/nonos-std/sys/pal/nonos/errno.rs) has no name for
/// it, and every name the table holds must be one std reads.
const NOT_PUBLISHED: [&str; 1] = ["EALREADY"];

/// The `[errors]` table: name to value.
fn table() -> BTreeMap<String, i64> {
    let body = SYSCALLS.split("\n[errors]\n").nth(1).expect("[errors]");
    let body = body.split("\n[").next().expect("its lines");
    body.lines()
        .filter_map(|l| {
            let (name, n) = l.split('#').next()?.split_once('=')?;
            Some((name.trim().to_string(), n.trim().parse().ok()?))
        })
        .collect()
}

/// `pub const NAME: TYPE = N;` lines of `src`: name to value, with the
/// microkernel's ERRNO_X read as EX and the positive POSIX values negated.
fn consts(src: &str, prefix: &str, negate: bool) -> BTreeMap<String, i64> {
    src.lines()
        .filter_map(|l| {
            let rest = l.trim().strip_prefix("pub const ")?.strip_prefix(prefix)?;
            let (name, value) = rest.split_once(':')?;
            let n: i64 =
                value.split('=').nth(1)?.trim().trim_end_matches(';').trim().parse().ok()?;
            Some((format!("E{}", name.trim().trim_start_matches('E')), if negate { -n } else { n }))
        })
        .collect()
}

fn kernel() -> Vec<(&'static str, BTreeMap<String, i64>)> {
    vec![
        ("posix.rs", consts(POSIX, "E", true)),
        ("io.rs", consts(IO, "E", true)),
        ("net.rs", consts(NET, "E", true)),
        ("errnos.rs", consts(MICRO, "ERRNO_", false)),
    ]
}

#[test]
fn every_errno_the_table_names_has_the_value_the_kernel_gives_it() {
    let table = table();
    assert!(table.len() >= 30, "read {} entries", table.len());
    let mut matched = 0;
    for (file, defined) in kernel() {
        assert!(defined.len() >= 20, "{file}: read {}", defined.len());
        for (name, value) in &table {
            if let Some(k) = defined.get(name) {
                assert_eq!(k, value, "{name}: {file} gives {k}, [errors] {value}");
                matched += 1;
            }
        }
    }
    assert!(matched >= table.len(), "only {matched} of {} matched a kernel name", table.len());
}

#[test]
fn every_errno_a_capability_call_answers_is_in_the_table() {
    let table = table();
    let micro = consts(MICRO, "ERRNO_", false);
    let mut answered: Vec<String> = Vec::new();
    for src in CALLS {
        for word in src.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
            if let Some(n) = word.strip_prefix("ERRNO_") {
                let name = format!("E{n}");
                assert!(micro.contains_key(&name), "{word} is no constant of errnos.rs");
                if !answered.contains(&name) {
                    answered.push(name);
                }
            }
        }
    }
    assert!(answered.len() >= 12, "read {answered:?}");
    for name in &answered {
        if NOT_PUBLISHED.contains(&name.as_str()) {
            assert!(
                !table.contains_key(name),
                "{name} is in [errors] now: take it off NOT_PUBLISHED"
            );
            continue;
        }
        assert_eq!(table.get(name), micro.get(name), "{name} is answered and not in [errors]");
    }
    for name in NOT_PUBLISHED {
        assert!(answered.iter().any(|a| a == name), "{name} is no longer answered");
    }
}
