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
//! A run interrupted mid-attempt, its logs cut short as a crash leaves them,
//! taken up from its flight recorder: the attempt it stopped in is rewound
//! as stuck, the task goes on from the next attempt, told why the last
//! failed attempt failed, and the run ships with
//! both logs whole. A shipped run stays shipped; a log that does not
//! replay is not resumed.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

use agent_forge::engine::{Answer, Ask, Engine, EngineError};
use agent_forge::forge::{resume_project, run_project, Config, ForgeError, Order, Outcome};
use agent_forge::purse::{HostKeyring, Keyring};
use agent_forge::tree::Tree;
use agent_graph::event::{Event, Why};

use crate::nevl_read::read;
use crate::project::{config, log, script, BAD, GOOD, KEY, PROMPT, SEALED, TEST};
use crate::scratch::Scratch;
use crate::script::Script;

/// An engine that stops the forge dead at its `left`th question.
pub(super) struct Crash<'a> {
    pub(super) inner: &'a mut Script,
    pub(super) left: usize,
}

impl Engine for Crash<'_> {
    fn ask(&mut self, ask: &Ask) -> Result<Answer, EngineError> {
        self.left -= 1;
        assert!(self.left > 0, "the machine went down");
        self.inner.ask(ask)
    }
}

pub(super) fn go<E: Engine>(
    engine: &mut E,
    dir: &Path,
    resume: bool,
) -> Result<Outcome, ForgeError> {
    go_paying(engine, dir, resume, &config(false), &mut HostKeyring::default())
}

pub(super) fn go_paying<E: Engine>(
    engine: &mut E,
    dir: &Path,
    resume: bool,
    cfg: &Config,
    keyring: &mut dyn Keyring,
) -> Result<Outcome, ForgeError> {
    let seals = vec![(SEALED.to_string(), TEST.to_string())];
    let base = Tree::default();
    let order =
        Order { project: "adder", prompt: PROMPT, seals: &seals, approver: KEY, base: &base };
    match resume {
        true => resume_project(engine, keyring, cfg, &dir.join("run"), &order),
        false => run_project(engine, keyring, cfg, &dir.join("run"), &order),
    }
}

fn cut(path: &Path, tail: &[u8]) {
    let mut f = OpenOptions::new().append(true).open(path).unwrap_or_else(|e| panic!("{e}"));
    f.write_all(tail).unwrap_or_else(|e| panic!("{e}"));
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn an_interrupted_run_goes_on_from_its_log_and_ships() {
    let s = Scratch::new("resume");
    // Planner, red coder, reviewer never reached; the crash is at the
    // the question of second coder, inside attempt 2.
    let mut first = script(&[BAD, GOOD]);
    let crashed = catch_unwind(AssertUnwindSafe(|| {
        go(&mut Crash { inner: &mut first, left: 3 }, s.path(), false)
    }));
    assert!(crashed.is_err());
    cut(&s.path().join("run/log.ntge"), &[0, 0, 0]);
    cut(&s.path().join("run/log.nevl"), &[7; 30]);

    let mut second = script(&[GOOD]);
    let o = go(&mut second, s.path(), true).unwrap_or_else(|e| panic!("{e}"));
    assert!(o.shipped && o.merged == 1 && o.planned, "{o:?}");
    assert!(second.shown("planner").is_empty(), "the plan is not asked again");
    assert!(
        second.shown("coder").first().is_some_and(|c| c.contains("The tests failed")),
        "the resumed attempt is told why the last one failed"
    );
    let records = log(s.path());
    let at = |e: &dyn Fn(&Event) -> bool| {
        records.iter().filter(|r| e(&r.event)).map(|r| r.attempt).collect::<Vec<_>>()
    };
    assert_eq!(at(&|e| matches!(e, Event::Rewound { why: Why::Red, .. })), [1]);
    assert_eq!(at(&|e| matches!(e, Event::Rewound { why: Why::Stuck, .. })), [2]);
    assert_eq!(at(&|e| matches!(e, Event::Merged { .. })), [3]);
    let nevl = read(&fs::read(s.path().join("run/log.nevl")).unwrap_or_default())
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(nevl.last().map(|r| r.2), Some(0x0001));
}

#[cfg(target_os = "linux")] // runs in the forge's box: Linux namespaces (unshare, mount)
#[test]
fn a_shipped_run_resumed_stays_shipped_and_asks_nothing() {
    let s = Scratch::new("resume-shipped");
    let o = go(&mut script(&[GOOD]), s.path(), false).unwrap_or_else(|e| panic!("{e}"));
    assert!(o.shipped);
    let count = log(s.path()).len();
    let mut idle = Script::default();
    let again = go(&mut idle, s.path(), true).unwrap_or_else(|e| panic!("{e}"));
    assert!(again.shipped && idle.asked.is_empty());
    assert_eq!(log(s.path()).len(), count);
}
