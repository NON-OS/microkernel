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

//! The start rule (src/security/local_build/start_rule.rs) on the host, over
//! every form and the file root in its three shapes, as its Kani harnesses
//! prove it (security/local_build/harness.rs): the tool form is EPERM to
//! every subject; a rooted subject, or a rooted parent of `MkCapsuleLoad`,
//! is EPERM in every form; an unrooted one in any other form is admitted.

use alloc::string::String;

use crate::security::local_build::pcb_hold::rooted_by;
use crate::security::local_build::start_rule::{admits, Deny, Form};

const FORMS: [Form; 7] =
    [Form::Tool, Form::Release, Form::Copy, Form::Local, Form::Signed, Form::Load, Form::ToolRun];

/// No live record, the whole store, a root of its own.
fn roots() -> [Option<Option<String>>; 3] {
    [None, Some(None), Some(Some(String::from("/tmp/cc/7.1")))]
}

#[test]
fn the_tool_form_is_refused_to_every_subject() {
    for root in roots() {
        assert_eq!(admits(Form::Tool, rooted_by(&root)), Err(Deny), "{root:?}");
    }
}

#[test]
fn a_rooted_subject_is_refused_in_every_form() {
    for form in FORMS {
        assert_eq!(admits(form, rooted_by(&None)), Err(Deny), "{form:?}, no record");
        let own = Some(Some(String::from("/tmp/cc/7.1")));
        assert_eq!(admits(form, rooted_by(&own)), Err(Deny), "{form:?}, a root");
    }
}

#[test]
fn a_rooted_parent_of_a_load_is_refused() {
    let parent = Some(Some(String::from("/tmp/rs/3.2")));
    assert_eq!(admits(Form::Load, rooted_by(&parent)), Err(Deny));
    assert_eq!(admits(Form::Load, rooted_by(&None)), Err(Deny));
}

#[test]
fn an_unrooted_subject_is_admitted_in_every_other_form() {
    for form in FORMS.into_iter().filter(|f| *f != Form::Tool) {
        assert_eq!(admits(form, rooted_by(&Some(None))), Ok(()), "{form:?}");
    }
}

#[test]
fn each_form_has_a_name_of_its_own() {
    let names: alloc::vec::Vec<&str> = FORMS.iter().map(|f| f.name()).collect();
    for (i, n) in names.iter().enumerate() {
        assert!(!n.is_empty() && !names[i + 1..].contains(n), "{n}");
    }
}
