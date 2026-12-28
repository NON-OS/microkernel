// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! `tokio-test` runs from the first test, `tokio-test N` from test N and
//! `tokio-test resume` from the kept place. A batch stops at a test
//! boundary once it has run 240 s (`TOKIO_TEST_BATCH` seconds where set),
//! so a bounded boot can resume it.

use std::time::Instant;

use test::{ShouldPanic, TestDescAndFn, TestFn};

use super::place::{self, Place};
use super::{hook, record};

const BATCH_SECONDS: u64 = 240;

/// The verdict of one test that did not end the process.
enum Verdict {
    Pass,
    Fail(String),
    Skip(&'static str),
}

/// The test runner of the tokio-test target (`custom_test_frameworks`). The
/// harness of rustc hands the cases over in name order, which keeps N and
/// the place of a resume the same from build to build.
pub fn all(cases: &[&TestDescAndFn]) {
    let names: Vec<String> = cases.iter().map(|t| record::name(t.desc.name.as_slice())).collect();
    let arg = std::env::args().nth(1);
    if arg.as_deref() == Some("resume") && place::done() {
        record::line(&place::kept());
        return;
    }
    let mut p = place::begin(arg.as_deref(), &names);
    hook::install();
    let start = Instant::now();
    let batch = batch_seconds();
    let first = p.at;
    while let (Some(t), Some(name)) = (cases.get(p.at), names.get(p.at)) {
        if p.at > first && start.elapsed().as_secs() >= batch {
            record::line(&format!("BATCH stops before {} {name}: run tokio-test resume", p.at));
            place::write(&p);
            return;
        }
        record::line(&format!("RUN {} {name}", p.at));
        p.running = true;
        place::write(&p);
        hook::running(p, name);
        let verdict = verdict(t);
        let c = &mut p.counts;
        match verdict {
            Verdict::Pass => {
                c.pass = c.pass.saturating_add(1);
                record::line(&format!("PASS {name}"));
            }
            Verdict::Fail(why) => {
                c.fail = c.fail.saturating_add(1);
                record::line(&format!("FAIL {name} ({})", record::reason(&why)));
            }
            Verdict::Skip(why) => {
                c.skip = c.skip.saturating_add(1);
                record::line(&format!("SKIP {name}: {why}"));
            }
        }
        p.at = p.at.saturating_add(1);
        p.running = false;
        place::write(&p);
    }
    summary(&p, cases.len());
}

fn verdict(t: &TestDescAndFn) -> Verdict {
    if t.desc.ignore {
        return Verdict::Skip("marked #[ignore]");
    }
    if !matches!(t.desc.should_panic, ShouldPanic::No) {
        return Verdict::Skip("it must panic and go on, and a NONOS program aborts on a panic");
    }
    match t.testfn {
        TestFn::StaticTestFn(f) => match f() {
            Ok(()) => Verdict::Pass,
            Err(why) => Verdict::Fail(why),
        },
        _ => Verdict::Skip("a benchmark"),
    }
}

fn summary(p: &Place, total: usize) {
    let c = p.counts;
    let line = format!(
        "SUMMARY total {total} pass {} fail {} crash {} timeout 0 skip {}",
        c.pass, c.fail, c.crash, c.skip
    );
    record::line(&line);
    place::finish(&line);
}

fn batch_seconds() -> u64 {
    std::env::var("TOKIO_TEST_BATCH").ok().and_then(|s| s.parse().ok()).unwrap_or(BATCH_SECONDS)
}
