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

//! The tool form glue (the start and mask pages of the ADR 0006 plan), the
//! `MkLocalSign` part of unit 4b: a caller held to a root, of a tool
//! namespace, or with no live record is EPERM, asked of its process, before
//! `digest_in` reads a byte. Unit 8 adds the tool form itself.

use super::pcb_hold::rooted_by;
use super::{at, body, LOCAL, MARK};

const SIGN: &str = include_str!("../../../../../src/syscall/microkernel/local_sign.rs");
const TRUST: &str = include_str!("../../../../../src/syscall/contract/cap_table/mk_trust.rs");
const BOOTED: &str =
    include_str!("../../../../../userland/capsule_spawn_proof/src/local_build/tool_sign.rs");
const SIGNALS: &str = include_str!("../../../../../src/process/signal/constants.rs");
const FAULT: &str = include_str!("../../../../../src/process/exit/group_exit.rs");

#[test]
fn mk_local_sign_refuses_each_caller_before_digest_in() {
    let f = body(SIGN, "pub fn sys_local_sign(");
    let refused =
        at(f, "if refused(crate::process::current_process_id()) {\n        return ERRNO_PERM;");
    for later in ["digest_in(", "within_own_authority(", "sign(&digest", "copy_to_user("] {
        assert!(refused < at(f, later), "{later} before the refusal");
    }
    assert!(!f.contains("current_pid()"), "asked of a thread, not its process");
    let rule = body(SIGN, "fn refused(pid: Option<u32>) -> bool {");
    assert!(rule.contains("let Some(pid) = pid else { return true };"), "no pid admitted");
    let any = "crate::process::rooted(pid) || crate::process::tool_namespace(pid)";
    assert!(rule.contains(any), "{rule}");
}

#[test]
fn each_reader_answers_the_stricter_way_for_no_live_record() {
    // No live record: file_root answers None, which reads as rooted, and
    // tool_namespace answers true, so either clause refuses it.
    let root = body(LOCAL, "pub fn file_root(");
    assert!(root.contains("let p = super::tool_mark::live(pid)?;"), "{root}");
    assert!(body(MARK, "pub fn rooted(").contains("rooted_by(&file_root(pid))"));
    assert!(rooted_by(&None), "no live record reads as rooted");
    let live = body(MARK, "pub(super) fn live(");
    assert!(live.contains("ProcessState::Zombie(_) | ProcessState::Terminated(_)"));
    let ns = body(MARK, "pub fn tool_namespace(");
    assert!(ns.contains("map_or(true,"), "no live record reads as no tool namespace");
}

#[test]
fn the_comment_of_the_install_status_gate_names_every_holder() {
    let said = "A holder of LocalSign may leave the failed job line of its own pid\n         * \
                here and nothing else; cap_audit lists the holders.";
    assert!(TRUST.contains(said));
    assert!(!TRUST.contains("alone holds LocalSign"));
}

#[test]
fn the_booted_check_takes_the_sigsys_end_alone() {
    assert!(SIGNALS.contains("pub const SIGSYS: u8 = 31;"));
    assert!(FAULT.contains("end_group_on_exception(signo, signo as i32 + 128)"));
    assert!(BOOTED.contains("const ENDED_BY_SIGSYS: i32 = 128 + 31;"));
    let asked = body(BOOTED, "fn asked(mode: &str)");
    assert!(asked.contains("[] if out.status.code() == Some(ENDED_BY_SIGSYS) =>"), "{asked}");
    assert!(!asked.contains("!out.status.success()"), "any failure taken: {asked}");
}
