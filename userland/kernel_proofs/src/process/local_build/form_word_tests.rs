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

//! The form word of `MkProcSpawn` (ADR 0006, start page, T5 of its fourth
//! review): the tool bit beside the release form, a certificate or a
//! trailer, with no manifest or one past a root, or with no image, is
//! EINVAL; a well-formed tool form is EPERM by the start rule; both before
//! the hold, so nothing is reserved or copied.

use super::{at, body};

#[path = "../../../../../src/syscall/microkernel/proc_spawn/form.rs"]
mod form;

use form::{tool_form, ROOT_MAX, TOOL_FORM};

const SPAWN_CALL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/mod.rs");
const TOOL: &str = include_str!("../../../../../src/syscall/microkernel/proc_spawn/tool.rs");
const RELEASE: u32 = 1 << 8;

#[test]
fn the_tool_bit_is_past_the_routes_and_the_release_bit() {
    assert_eq!(TOOL_FORM, 1 << 9);
    assert_eq!(TOOL_FORM & (RELEASE | 0x3f), 0);
}

#[test]
fn a_tool_form_with_no_manifest_is_einval() {
    // With no manifest and no trailer the request would reach the copy form.
    assert_eq!(tool_form(TOOL_FORM, false, 0, 0, 0, 64), None);
    assert_eq!(tool_form(TOOL_FORM | 0x11, false, 0, 0, 0, 64), None);
}

#[test]
fn a_tool_form_past_a_root_or_with_no_image_is_einval() {
    // The bound of the local form, before the start rule.
    assert_eq!(ROOT_MAX, 4096);
    assert_eq!(tool_form(TOOL_FORM, false, 0, ROOT_MAX, 0, 64), Some(true));
    assert_eq!(tool_form(TOOL_FORM, false, 0, ROOT_MAX + 1, 0, 64), None);
    assert_eq!(tool_form(TOOL_FORM, false, 0, u32::MAX, 0, 64), None);
    assert_eq!(tool_form(TOOL_FORM, false, 0, 9, 0, 0), None);
}

#[test]
fn the_tool_bit_beside_another_form_is_einval() {
    assert_eq!(tool_form(TOOL_FORM | RELEASE, true, 0, 9, 0, 64), None);
    assert_eq!(tool_form(TOOL_FORM, false, 64, 9, 0, 64), None);
    assert_eq!(tool_form(TOOL_FORM, false, 0, 9, 32, 64), None);
}

#[test]
fn a_well_formed_tool_form_is_asked_and_no_bit_is_no_tool_form() {
    assert_eq!(tool_form(TOOL_FORM, false, 0, 9, 0, 64), Some(true));
    for (release, cert, manifest, trailer) in
        [(false, 0, 0, 0), (true, 0, 9, 32), (false, 64, 9, 32), (false, 0, 5000, 32)]
    {
        assert_eq!(tool_form(0x11, release, cert, manifest, trailer, 0), Some(false));
    }
}

#[test]
fn the_word_is_read_before_the_hold_and_every_start() {
    let run = body(SPAWN_CALL, "fn run(");
    let masked = at(run, "req.reserved & !(RELEASE_FORM | TOOL_FORM),");
    let lens = at(run, "(req.cert_len, req.manifest_len, req.trailer_len);");
    let asked = at(run, "tool_form(req.reserved, release, cert, manifest, trailer, req.elf_len);");
    let einval = at(run, "let Some(tool) = tool else { return Err(ERRNO_INVAL) };");
    let rule = at(run, "check(form, crate::process::current_process_id())");
    let eperm = at(run, "return Err(tool::refused());");
    assert!(masked < lens && lens < asked && asked < einval && einval < rule && rule < eperm);
    for later in ["let _held = hold(&[", "read_blob(", "copy(&req", "local(&req", "spawn_child("] {
        assert!(eperm < at(run, later), "{later} comes before the form word or the rule");
    }
}

#[test]
fn the_tool_arm_waits_for_unit_8_behind_the_start_rule() {
    // The start rule refuses the tool form first (start_rule_tests); the arm
    // of tool.rs, and its line, are kept for unit 8, reached only by a tool
    // the rule admits, and refuse it too.
    let run = body(SPAWN_CALL, "fn run(");
    let rule = at(run, "check(form, crate::process::current_process_id())");
    assert!(rule < at(run, "return Err(tool::refused());"));
    let refused = body(TOOL, "pub(super) fn refused(");
    assert!(refused.contains("[CAP-DENY] proc spawn: pid={caller} tool form, not admitted yet"));
    assert!(refused.trim_end().ends_with("ERRNO_PERM"));
    assert!(!TOOL.contains("read_user") && !TOOL.contains("hold("));
}
