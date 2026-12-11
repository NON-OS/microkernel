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

//! Whether what a spec writer answered is a suite to seal: a specification,
//! and test files in the language of the project that parse and fail on an
//! empty tree, run in the box. A test that passes with no code at all asks
//! for nothing, and one its language cannot read tests nothing.

use std::fs;
use std::path::{Path, PathBuf};

use super::posix::bashisms;
use crate::agents::{Edit, Lang};
use crate::check::{complaint, run_tests};
use crate::jail::Boxed;
use crate::tree::{clear, Change, Tree};

/// Why the files are not a suite to seal, if they are not.
pub fn judge(files: &[Edit], lang: Lang, work: &Path, tools: &[PathBuf]) -> Result<(), String> {
    if !files.iter().any(|f| f.path == "SPEC.md" && !f.content.trim_ascii().is_empty()) {
        return Err("there is no SPEC.md".into());
    }
    let tests = suite(files, lang);
    if tests.is_empty() {
        return Err(format!("there is no tests/sealed/test_<name>.{}", lang.ext()));
    }
    // A shell suite written in bash fails in the box whatever the code does.
    let written =
        |t: &&Edit| Change { path: t.path.clone(), before: None, after: Some(t.content.clone()) };
    let bash = bashisms(&tests.iter().map(written).collect::<Vec<_>>());
    if !bash.is_empty() {
        return Err(bash.trim().to_string());
    }
    let mut tree = Tree::default();
    tests.iter().for_each(|t| {
        tree.files.insert(t.path.clone(), t.content.clone());
    });
    let (wt, stage) = (work.join("check/tree"), work.join("check/box"));
    // A check from an earlier try is replaced whole.
    clear(&work.join("check")).map_err(|e| e.to_string())?;
    tree.write(&wt).map_err(|e| e.to_string())?;
    fs::create_dir_all(&stage).map_err(|e| e.to_string())?;
    let b = Boxed { stage: &stage, worktree: &wt, writes: &[], added: None, tools };
    for t in &tests {
        if let Some(said) = complaint(&b, &t.path) {
            return Err(format!("{} does not parse: {said}", t.path));
        }
    }
    let paths: Vec<String> = tests.iter().map(|t| t.path.clone()).collect();
    match run_tests(&b, &paths).iter().find(|o| o.passed) {
        Some(o) => Err(format!("{} passes with no code at all, so it asks for nothing", o.path)),
        None => Ok(()),
    }
}

/// The test files of an answer: files of the language of the project,
/// directly in tests/sealed/.
pub fn suite(files: &[Edit], lang: Lang) -> Vec<&Edit> {
    let end = format!(".{}", lang.ext());
    let named = |p: &str| p.strip_prefix("tests/sealed/test_").is_some_and(|n| !n.contains('/'));
    files.iter().filter(|f| named(&f.path) && f.path.ends_with(&end)).collect()
}
