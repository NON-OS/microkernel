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
//! What is not taken up again: a log a byte of which was changed, which the
//! replay refuses, and a run whose plan record is gone.

use std::fs;

use agent_forge::forge::ForgeError;

use super::resume_tests::go;
use crate::project::{script, BAD, GOOD};
use crate::scratch::Scratch;

#[test]
fn a_log_that_does_not_replay_is_not_resumed() {
    let s = Scratch::new("resume-forged");
    let _ = go(&mut script(&[BAD, BAD, BAD]), s.path(), false);
    let path = s.path().join("run/log.ntge");
    let mut bytes = fs::read(&path).unwrap_or_default();
    let mid = bytes.len() / 2;
    bytes[mid] ^= 1;
    fs::write(&path, &bytes).unwrap_or_else(|e| panic!("{e}"));
    let refused = go(&mut script(&[GOOD]), s.path(), true);
    assert!(matches!(refused, Err(ForgeError::Refused(_))), "{refused:?}");
}

#[test]
fn a_run_without_its_plan_record_is_not_resumed() {
    let s = Scratch::new("resume-noplan");
    let _ = go(&mut script(&[BAD, BAD, BAD]), s.path(), false);
    fs::remove_file(s.path().join("run/plan.txt")).unwrap_or_else(|e| panic!("{e}"));
    let refused = go(&mut script(&[GOOD]), s.path(), true);
    assert!(
        matches!(&refused, Err(ForgeError::Resume(w)) if w.starts_with("plan.txt")),
        "{refused:?}"
    );
}
