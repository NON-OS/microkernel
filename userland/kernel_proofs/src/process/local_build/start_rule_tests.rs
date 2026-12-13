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
//! every form, the file root in its three shapes and the tool column, as its
//! Kani harnesses prove it (security/local_build/harness.rs): a rooted
//! subject, or a rooted parent of `MkCapsuleLoad`, is EPERM in every form
//! but the tool form; the tool form is admitted only to a rooted tool a
//! caller started, holding LocalSign and ProcessSpawn, each by its bit.

use alloc::string::String;

use crate::security::local_build::pcb_hold::rooted_by;
use crate::security::local_build::start_rule::{admits, holds_both, Deny, Form, StartedBy};
use crate::security::local_build::start_rule::{LOCAL_SIGN, PROCESS_SPAWN};

const FORMS: [Form; 7] =
    [Form::Tool, Form::Release, Form::Copy, Form::Local, Form::Signed, Form::Load, Form::ToolRun];
const BOTH: u64 = LOCAL_SIGN | PROCESS_SPAWN;
const BY: [Option<StartedBy>; 3] = [None, Some(StartedBy::Caller), Some(StartedBy::Kernel)];

/// No live record, the whole store, a root of its own.
fn roots() -> [Option<Option<String>>; 3] {
    [None, Some(None), Some(Some(String::from("/tmp/cc/7.1")))]
}

#[test]
fn the_tool_form_is_admitted_only_to_a_rooted_tool_a_caller_started_with_both_bits() {
    let own = rooted_by(&Some(Some(String::from("/tmp/cc/7.1"))));
    assert_eq!(admits(Form::Tool, own, true, Some(StartedBy::Caller), BOTH), Ok(()));
    for root in roots() {
        for tool in [false, true] {
            for by in BY {
                for caps in [0, LOCAL_SIGN, PROCESS_SPAWN, BOTH, u64::MAX] {
                    let rooted = rooted_by(&root);
                    let want =
                        rooted && tool && by == Some(StartedBy::Caller) && caps & BOTH == BOTH;
                    let got = admits(Form::Tool, rooted, tool, by, caps).is_ok();
                    assert_eq!(got, want, "{root:?} {tool} {by:?} {caps:#x}");
                }
            }
        }
    }
}

#[test]
fn a_tool_the_kernel_started_is_refused_every_start() {
    for form in FORMS {
        assert_eq!(admits(form, true, true, Some(StartedBy::Kernel), u64::MAX), Err(Deny));
    }
}

#[test]
fn each_bit_is_tested_by_itself() {
    assert!(holds_both(BOTH) && holds_both(u64::MAX));
    assert!(!holds_both(LOCAL_SIGN) && !holds_both(PROCESS_SPAWN) && !holds_both(0));
    assert!(!holds_both(!LOCAL_SIGN) && !holds_both(!PROCESS_SPAWN));
    let defs = include_str!("../../../../../src/capabilities/types/defs.rs");
    assert!(defs.contains("LocalSign = 1 << 33,") && LOCAL_SIGN == 1 << 33);
    assert!(defs.contains("ProcessSpawn = 1 << 44,") && PROCESS_SPAWN == 1 << 44);
}

#[test]
fn a_rooted_subject_is_refused_in_every_other_form() {
    for form in FORMS.into_iter().filter(|f| *f != Form::Tool) {
        for (tool, by) in [(false, None), (true, Some(StartedBy::Caller))] {
            assert_eq!(admits(form, rooted_by(&None), tool, by, BOTH), Err(Deny), "{form:?}");
            let own = Some(Some(String::from("/tmp/cc/7.1")));
            assert_eq!(admits(form, rooted_by(&own), tool, by, BOTH), Err(Deny), "{form:?}");
        }
    }
}

#[test]
fn a_rooted_parent_of_a_load_is_refused() {
    let parent = Some(Some(String::from("/tmp/rs/3.2")));
    assert_eq!(admits(Form::Load, rooted_by(&parent), false, None, BOTH), Err(Deny));
    assert_eq!(admits(Form::Load, rooted_by(&None), false, None, BOTH), Err(Deny));
}

#[test]
fn an_unrooted_subject_is_admitted_in_every_other_form() {
    for form in FORMS.into_iter().filter(|f| *f != Form::Tool) {
        assert_eq!(admits(form, rooted_by(&Some(None)), false, None, 0), Ok(()), "{form:?}");
    }
}

#[test]
fn each_form_has_a_name_of_its_own() {
    let names: alloc::vec::Vec<&str> = FORMS.iter().map(|f| f.name()).collect();
    for (i, n) in names.iter().enumerate() {
        assert!(!n.is_empty() && !names[i + 1..].contains(n), "{n}");
    }
}
