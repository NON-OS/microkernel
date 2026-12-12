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

//! The test run of a juror on a sealed-tests bounty, the Runner of
//! nonos_nox_work jury_judge: the solution of a claim is the worktree, the
//! tests of the vault are seen read-only at /tmp/added, and each test file
//! runs in the box of the forge, with no network and nothing else of the
//! machine. Both are file sets (nonos_nox_work files). A claim passes when
//! every test file ran and passed; a test file no runner takes is one the
//! poster owes, and a box that does not start is no vote.

use std::fs;
use std::path::{Path, PathBuf};

use nonos_nox_work::files::unpack;
use nonos_nox_work::jury_judge::Runner;

use crate::check::{command, run_tests, target};
use crate::jail::Boxed;
use crate::tree::{clear, Tree};

const ADDED: &str = "/tmp/added";

/// The runner of a juror: `work` a folder of its own, cleared on each run.
pub struct JuryRun<'a> {
    pub work: &'a Path,
    pub tools: &'a [PathBuf],
}

impl Runner for JuryRun<'_> {
    fn tests_ok(&self, archive: &[u8]) -> bool {
        let runs = |p: &str| target(p).is_some() || command(p).is_some();
        unpack(archive).is_some_and(|t| !t.is_empty() && t.iter().all(|(p, _)| runs(p)))
    }

    fn run(&self, archive: &[u8], solution: &[u8]) -> Option<bool> {
        let tests = unpack(archive)?;
        let Some(files) = unpack(solution) else { return Some(false) };
        let dir = self.work.join("jury");
        let (wt, added, stage) = (dir.join("tree"), dir.join("added"), dir.join("box"));
        clear(&dir).ok()?;
        Tree { files: files.into_iter().collect() }.write(&wt).ok()?;
        let paths: Vec<String> = tests.iter().map(|(p, _)| format!("{ADDED}/{p}")).collect();
        Tree { files: tests.into_iter().collect() }.write(&added).ok()?;
        fs::create_dir_all(&stage).ok()?;
        let b = Boxed {
            stage: &stage,
            worktree: &wt,
            writes: &[],
            added: Some(&added),
            tools: self.tools,
        };
        let ran = run_tests(&b, &paths);
        ran.iter().all(|o| o.ran).then(|| ran.iter().all(|o| o.passed))
    }
}
