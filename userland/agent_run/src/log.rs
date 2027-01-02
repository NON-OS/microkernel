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

//! The records a run writes, in the forms abi/event_log.md gives them.

use nonos_eventlog::{
    BoxRun, BuildDone, Edit, Event, LogHeader, LogWriter, Outcome, Role, SealedApproval, TaskClose,
    TaskOpen, TestRun, TestSealed,
};

use crate::ports::{BoxEnd, Verdict};

/// The one task of a run and the one agent on it.
pub const TASK: u32 = 1;
pub const AGENT: u16 = 1;

/// The run's log, with the time of each record given by the caller.
pub struct Log {
    pub w: LogWriter,
}

impl Log {
    pub fn new(header: LogHeader) -> Log {
        Log { w: LogWriter::new(header) }
    }

    fn put(&mut self, t_ms: u64, e: &Event) {
        // A record the codec refuses (a text over MAX_TEXT) is cut, never lost.
        if self.w.append(t_ms, e).is_err() {
            let _ = self.w.append(t_ms, &Event::Unknown { kind: 0, body: &[] });
        }
    }

    pub fn sealed(&mut self, t: u64, digest: [u8; 32], suite: &str) {
        self.put(t, &Event::TestSealed(TestSealed { digest, suite }));
    }

    pub fn approval(&mut self, t: u64, approved: bool, digest: [u8; 32], suite: &str) {
        self.put(t, &Event::SealedApproval(SealedApproval { approved, digest, suite }));
    }

    /// The person decided on a file the reviewer rejected, whose bytes
    /// hash to `digest`: shipped over the reviewer, or not. The town hall
    /// of the City counts it with the approvals and rejections of the
    /// person, and the suite names the file, the decision and the reason.
    pub fn decided(&mut self, t: u64, yes: bool, digest: [u8; 32], target: &str, why: &str) {
        let suite = match yes {
            true => alloc::format!("{target}: the person shipped it over the reviewer: {why}"),
            false => {
                alloc::format!("{target}: the person did not ship it over the reviewer: {why}")
            }
        };
        self.put(
            t,
            &Event::SealedApproval(SealedApproval { approved: yes, digest, suite: &suite }),
        );
    }

    pub fn open(&mut self, t: u64, title: &str) {
        let e = TaskOpen { task: TASK, agent: AGENT, role: Role::Builder, parent: TASK, title };
        self.put(t, &Event::TaskOpen(e));
    }

    pub fn edit(&mut self, t: u64, path: &str, size: u64) {
        let added = u32::try_from(size).unwrap_or(u32::MAX);
        self.put(t, &Event::Edit(Edit { task: TASK, agent: AGENT, added, removed: 0, size, path }));
    }

    pub fn tested(&mut self, t: u64, v: &Verdict, suite: &str) {
        let (passed, failed, duration_ms) = (v.passed, v.failed, v.duration_ms);
        let e =
            TestRun { task: TASK, passed, failed, ignored: 0, duration_ms, sealed: true, suite };
        self.put(t, &Event::TestRun(e));
    }

    /// A check of an objection of the reviewer, run in the box as a test
    /// that is not sealed.
    pub fn checked(&mut self, t: u64, v: &Verdict, suite: &str) {
        let (passed, failed, duration_ms) = (v.passed, v.failed, v.duration_ms);
        let e =
            TestRun { task: TASK, passed, failed, ignored: 0, duration_ms, sealed: false, suite };
        self.put(t, &Event::TestRun(e));
    }

    /// A box that ended before the sealed test did.
    pub fn box_ended(&mut self, t: u64, end: &BoxEnd) {
        let e = BoxRun {
            started: end.started,
            exit: end.exit,
            refused: [0; nonos_eventlog::BOX_KINDS],
            policy: [0; 32],
            preset: end.why,
        };
        self.put(t, &Event::BoxRun(e));
    }

    pub fn close(&mut self, t: u64, outcome: Outcome) {
        self.put(t, &Event::TaskClose(TaskClose { task: TASK, agent: AGENT, outcome }));
    }

    /// The end of the run: shipped with the digest of the file, or not, with why.
    pub fn done(&mut self, t: u64, ok: bool, artifact: [u8; 32], target: &str) {
        let e = BuildDone { task: TASK, ok, duration_ms: 0, artifact, receipt: [0; 32], target };
        self.put(t, &Event::BuildDone(e));
    }
}
