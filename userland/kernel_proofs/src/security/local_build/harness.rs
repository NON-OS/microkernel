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

//! For every form and every file root, in its three shapes: the tool form
//! is refused to every subject, a rooted subject is refused in every form,
//! and an unrooted one is admitted in every other form.

use alloc::string::String;

use super::pcb_hold::rooted_by;
use super::start_rule::{admits, Form};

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

#[kani::proof]
#[kani::unwind(12)]
fn only_an_unrooted_subject_in_a_form_other_than_the_tool_form_is_admitted() {
    let form = any_form();
    let root = any_root();
    let admitted = admits(form, rooted_by(&root)).is_ok();
    assert!(admitted == (matches!(root, Some(None)) && form != Form::Tool));
}

#[kani::proof]
#[kani::unwind(12)]
fn the_tool_form_is_refused_to_every_subject() {
    let root = any_root();
    assert!(admits(Form::Tool, rooted_by(&root)).is_err());
}
