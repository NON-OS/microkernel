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
//! A cargo test run as a test record: the `test result:` lines libtest
//! prints, one per test binary, summed into one run of `suite`.

use std::io::Read;

use nonos_eventlog::{Event, TestRun};

use crate::sh::fit;
use crate::store;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub passed: u32,
    pub failed: u32,
    pub ignored: u32,
    pub ms: u32,
    pub binaries: u32,
}

/// The number before `word` in a result line, as in `23 passed`.
fn count(line: &str, word: &str) -> Result<u32, String> {
    let odd = || format!("no count before `{word}` in {line:?}");
    let at = line.find(&format!(" {word}")).ok_or_else(odd)?;
    line[..at].rsplit(' ').next().and_then(|n| n.parse().ok()).ok_or_else(odd)
}

/// The run time at the end of a result line, as in `finished in 0.97s`.
fn millis(line: &str) -> Result<u32, String> {
    let odd = || format!("no run time in {line:?}");
    let secs = line.split_once("finished in ").ok_or_else(odd)?.1;
    let secs = secs.strip_suffix('s').ok_or_else(odd)?;
    let (whole, frac) = secs.split_once('.').unwrap_or((secs, "0"));
    let frac: String = frac.chars().chain("000".chars()).take(3).collect();
    Ok(whole.parse::<u32>().map_err(|_| odd())? * 1000 + frac.parse::<u32>().map_err(|_| odd())?)
}

/// The sum of every `test result:` line in `output`; a line that does not
/// read is named.
pub fn tally(output: &str) -> Result<Tally, String> {
    let mut t = Tally::default();
    for line in output.lines().filter(|l| l.starts_with("test result: ")) {
        t.passed += count(line, "passed;")?;
        t.failed += count(line, "failed;")?;
        t.ignored += count(line, "ignored;")?;
        t.ms += millis(line)?;
        t.binaries += 1;
    }
    Ok(t)
}

pub fn run(path: &str, task: u32, suite: &str) -> Result<String, String> {
    let mut output = String::new();
    std::io::stdin().read_to_string(&mut output).map_err(|e| format!("stdin: {e}"))?;
    let t = tally(&output)?;
    if t.binaries == 0 {
        return Err(String::from("no `test result:` line on stdin"));
    }
    let mut log = store::open(path, store::now_ms())?;
    let at = store::since_start(&log, store::now_ms());
    let run = TestRun {
        task,
        passed: t.passed,
        failed: t.failed,
        ignored: t.ignored,
        duration_ms: t.ms,
        sealed: false,
        suite: fit(suite),
    };
    log.append(at, &Event::TestRun(run)).map_err(|e| format!("{e:?}"))?;
    store::save(path, log)?;
    Ok(format!("{path}: {suite} {} passed, {} failed, {} ignored", t.passed, t.failed, t.ignored))
}
