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

//! For every form, every file root in its three shapes, the tool mark,
//! who started it and the two bits: the tool form is admitted only to a
//! rooted tool a caller started, holding LocalSign and ProcessSpawn; a
//! rooted subject is refused every other form; an unrooted one is admitted
//! every other form, whatever else its record says.

use alloc::string::String;

use super::pcb_hold::rooted_by;
use super::start_rule::{admits, Form, StartedBy, LOCAL_SIGN, PROCESS_SPAWN};

const FORMS: [Form; 7] =
    [Form::Tool, Form::Release, Form::Copy, Form::Local, Form::Signed, Form::Load, Form::ToolRun];

fn any_form() -> Form {
    let i: usize = kani::any();
    kani::assume(i < FORMS.len());
    FORMS[i]
}

/// A file root as `file_root` answers it: no live record, the whole store,
/// or a root of its own.
fn any_root() -> Option<Option<String>> {
    let shape: u8 = kani::any();
    kani::assume(shape < 3);
    match shape {
        0 => None,
        1 => Some(None),
        _ => Some(Some(String::from("/tmp/cc/7.1"))),
    }
}

/// No starter, a caller or the kernel.
fn any_by() -> Option<StartedBy> {
    let shape: u8 = kani::any();
    kani::assume(shape < 3);
    match shape {
        0 => None,
        1 => Some(StartedBy::Caller),
        _ => Some(StartedBy::Kernel),
    }
}

/// Neither bit, either one alone, or both, beside any other bit.
fn any_caps() -> u64 {
    let (sign, spawn, rest): (bool, bool, bool) = (kani::any(), kani::any(), kani::any());
    let other = if rest { !(LOCAL_SIGN | PROCESS_SPAWN) } else { 0 };
    other | if sign { LOCAL_SIGN } else { 0 } | if spawn { PROCESS_SPAWN } else { 0 }
}

#[kani::proof]
#[kani::unwind(12)]
fn only_an_unrooted_subject_in_a_form_other_than_the_tool_form_is_admitted() {
    let form = any_form();
    let root = any_root();
    let (tool, by, caps) = (kani::any(), any_by(), any_caps());
    kani::assume(form != Form::Tool);
    let admitted = admits(form, rooted_by(&root), tool, by, caps).is_ok();
    assert!(admitted == matches!(root, Some(None)));
}

/// The tool mark and starter of the record `root` was read from: a pid
/// with no live record is no tool and started by no one (tool_mark.rs).
fn any_mark(root: &Option<Option<String>>) -> (bool, Option<StartedBy>) {
    let (tool, by): (bool, Option<StartedBy>) = (kani::any(), any_by());
    if root.is_none() {
        return (false, None);
    }
    (tool, by)
}

#[kani::proof]
#[kani::unwind(12)]
fn the_tool_form_is_admitted_only_to_a_rooted_tool_a_caller_started_with_both_bits() {
    let root = any_root();
    let ((tool, by), caps) = (any_mark(&root), any_caps());
    let admitted = admits(Form::Tool, rooted_by(&root), tool, by, caps).is_ok();
    let both = caps & LOCAL_SIGN != 0 && caps & PROCESS_SPAWN != 0;
    let want = matches!(root, Some(Some(_))) && tool && by == Some(StartedBy::Caller) && both;
    assert!(admitted == want);
}
