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

//! The bytes op 14 takes, pinned in the kernel source: their length bound
//! before any copy, the libc list equal to the kernel one, and the record
//! of an enrol asked before the restore.

use super::consent_sources::{code, HANDLER};

const RESTORE: &str = include_str!("../../../../src/security/dev_roots/restore.rs");

#[test]
fn the_libc_list_is_the_kernel_list_and_asks_ops_fourteen_and_fifteen() {
    use crate::security::release_roots::sealed_rule::BODY_LEN;
    let libc = code(include_str!("../../../libc/src/slice/kept_roots.rs"));
    assert_eq!(17 + 12 * 81 + 32, BODY_LEN + 32, "the libc list length is not the kernel one");
    assert!(libc.contains("pub const KEPT_ROOTS_LEN: usize = 17 + 12 * 81 + 32;"));
    assert!(libc.contains("pub const KEPT_READ_LEN: usize = KEPT_ROOTS_LEN + 8;"));
    assert!(
        libc.contains("const RESTORE_ROOTS: u64 = 14;")
            && libc.contains("const READ_SEALED: u64 = 15;")
    );
    assert!(libc.contains("[RESTORE_ROOTS, ptr, len, 0, 0, 0]"));
    assert!(libc.contains("[READ_SEALED, written, ptr, 0, 0, 0]"));
}

#[test]
fn an_oversize_length_is_refused_before_any_copy_and_the_first_early_ask_recorded() {
    let h = code(HANDLER);
    let head = "pub(super) fn restore_roots(list: u64, len: u64) -> i64 {";
    let body = &h[h.find(head).unwrap() + head.len()..];
    let over = body.find("(_, n) if n > KEPT_MAX as u64 => Given::Misshapen,").unwrap();
    let copy = body.find("read::<SEALED_LEN>(list)").unwrap();
    let check = body.find("validate_user_read(list, n as usize)").unwrap();
    assert!(over < copy && over < check, "an oversize length is read before it is refused");
    assert!(h.contains("SEALED_LEN + (MAX_ROOTS - MAX_RELEASE) * ENTRY_LEN;"));
    let gate = "if !restored() {\n        refused_early();\n        return ERRNO_AGAIN;";
    assert!(h.contains(gate), "an early ask refused without its record");
    let r = code(RESTORE);
    assert!(r.contains("record_once(&EARLY_NOTED, |line| {"));
}
