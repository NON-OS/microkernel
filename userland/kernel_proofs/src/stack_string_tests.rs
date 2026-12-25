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

//! The bounded strings a system call copies in from a program, read from
//! src as it ships: each is held in an array on the stack of its bound,
//! after the length is refused past that bound, so the call asks the heap
//! for nothing and a heap with no room left cannot end it in the OOM path.
//! The inbox names the IPC and stdin calls make are made on the stack too
//! (src/syscall/microkernel/stack_name.rs), and are the names `format!`
//! would make.

#[path = "../../../src/syscall/microkernel/stack_name.rs"]
mod stack_name;

use stack_name::StackName;

/// The file under src/syscall, the function, its bound and its length.
const STRINGS: &[(&str, &str, &str, &str)] = &[
    ("microkernel/ipc/lookup.rs", "pub fn sys_service_lookup(", "NAME_MAX", "name_len"),
    ("microkernel/ipc/register.rs", "pub fn sys_service_register(", "NAME_MAX", "name_len"),
    (
        "dispatch/router/admin/policy_push/string_arg.rs",
        "pub(super) fn push_string_arg(",
        "STR_MAX",
        "value_len",
    ),
];

/// What asks the heap for memory, as these files would write it.
const HEAP: &[&str] = &["vec!", "Vec::", ".to_vec()", "String::", "format!", "Box::new"];

fn read(file: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/syscall").join(file);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn at(text: &str, needle: &str, file: &str) -> usize {
    text.find(needle).unwrap_or_else(|| panic!("{file}: missing `{needle}`"))
}

#[test]
fn each_bounded_string_is_held_on_the_stack_of_its_bound() {
    for &(file, scope, bound, len) in STRINGS {
        let whole = read(file);
        let body = &whole[at(&whole, scope, file)..];
        let body = &body[..at(body, "\n}\n", file)];
        let refused = at(body, &format!("{len} > {bound}"), file);
        let held = at(body, &format!("let mut held = [0u8; {bound}];"), file);
        let slice = at(body, &format!("&mut held[..{len}];"), file);
        assert!(refused < held && held < slice, "{file}: the bound is checked, then held");
        for asks in HEAP {
            assert!(!body.contains(asks), "{file}: `{asks}` asks the heap");
        }
        assert!(!whole.contains("extern crate alloc"), "{file}: takes the heap");
    }
}

/// The files that name an inbox `proc.<pid>` or `stdin.<pid>` and only
/// lend the name, under src/syscall/microkernel.
const NAMERS: &[&str] = &[
    "ipc/send_to_pid.rs",
    "ipc/reply.rs",
    "ipc/reply_to.rs",
    "ipc/send_reply.rs",
    "ipc/send_reply_inbox.rs",
    "proc_stdin.rs",
    "proc_stdin/read.rs",
];

#[test]
fn each_lent_inbox_name_is_made_on_the_stack() {
    for file in NAMERS {
        let src = read(&format!("microkernel/{file}"));
        assert!(src.contains("StackName::"), "{file}: names no inbox on the stack");
        for heap in ["format!(\"proc.", "format!(\"stdin."] {
            assert!(!src.contains(heap), "{file}: `{heap}` asks the heap");
        }
    }
}

#[test]
fn a_stack_name_is_the_name_format_makes() {
    let mut edges = vec![0u64, 1, 9, 99, u64::from(u32::MAX), u64::MAX, u64::MAX - 1];
    for p in 1..20 {
        let ten = 10u64.pow(p);
        edges.extend([ten - 1, ten, ten + 1]);
    }
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    for _ in 0..2000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        edges.push(x >> (x % 64));
    }
    for n in edges {
        for prefix in ["proc.", "stdin.", "endpoint.", ""] {
            assert_eq!(StackName::of(prefix, n).as_str(), format!("{prefix}{n}"));
        }
        let pid = n as u32;
        assert_eq!(StackName::proc(pid).as_str(), format!("proc.{pid}"));
    }
}
