// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Where a run stands, in `TOKIO_TEST_ROOT` (default /tmp): tokio-test.at
//! holds "AT STATE PASS FAIL CRASH SKIP", STATE r while test AT runs and n
//! when it is next, and tokio-test.done marks a finished run. Both go with
//! the boot, as /tmp does.

use std::path::PathBuf;

use super::record;

/// The counts of a run so far.
#[derive(Clone, Copy, Default)]
pub struct Counts {
    pub pass: u32,
    pub fail: u32,
    pub crash: u32,
    pub skip: u32,
}

/// The test a run is at, whether it is running, and the counts.
#[derive(Clone, Copy, Default)]
pub struct Place {
    pub at: usize,
    pub running: bool,
    pub counts: Counts,
}

fn root() -> PathBuf {
    match std::env::var_os("TOKIO_TEST_ROOT") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from("/tmp"),
    }
}

/// Write the place; a run that cannot keep it still runs, it only cannot
/// resume.
pub fn write(p: &Place) {
    let c = p.counts;
    let state = if p.running { 'r' } else { 'n' };
    let text = format!("{} {state} {} {} {} {}\n", p.at, c.pass, c.fail, c.crash, c.skip);
    let _ = std::fs::write(root().join("tokio-test.at"), text);
}

/// "AT STATE PASS FAIL CRASH SKIP", or none when it is not that.
pub fn parse(text: &str) -> Option<Place> {
    let mut it = text.split_whitespace();
    let at = it.next()?.parse().ok()?;
    let running = match it.next()? {
        "r" => true,
        "n" => false,
        _ => return None,
    };
    let mut k = [0u32; 4];
    for v in &mut k {
        *v = it.next()?.parse().ok()?;
    }
    let counts = Counts { pass: k[0], fail: k[1], crash: k[2], skip: k[3] };
    it.next().is_none().then_some(Place { at, running, counts })
}

/// True when this boot already finished the run.
pub fn done() -> bool {
    root().join("tokio-test.done").exists()
}

/// Record that the run is complete in this boot, keeping its SUMMARY line.
pub fn finish(summary: &str) {
    let _ = std::fs::write(root().join("tokio-test.done"), format!("{summary}\n"));
}

/// The SUMMARY line the done mark keeps, or, for a mark that keeps none,
/// that the run is complete. Said again by a resume after the end: the run
/// that said it may have ended past its share of the serial console.
pub fn kept() -> String {
    let text = std::fs::read_to_string(root().join("tokio-test.done")).unwrap_or_default();
    match text.lines().next() {
        Some(line) if line.starts_with("SUMMARY total ") => line.to_string(),
        _ => "SUMMARY already complete in this boot".to_string(),
    }
}

/// Where this run starts: test N for an argument N, the kept place for
/// `resume`, with a test that was running there a CRASH, else the first.
pub fn begin(arg: Option<&str>, names: &[String]) -> Place {
    let Some(a) = arg else { return Place::default() };
    if a != "resume" {
        return Place { at: a.parse().unwrap_or(0), ..Place::default() };
    }
    let text = std::fs::read_to_string(root().join("tokio-test.at")).unwrap_or_default();
    let Some(mut p) = parse(&text) else { return Place::default() };
    if p.running {
        if let Some(name) = names.get(p.at) {
            record::line(&format!("CRASH {name} (it ended the process or was stopped)"));
            p.counts.crash = p.counts.crash.saturating_add(1);
        }
        p.at = p.at.saturating_add(1);
        p.running = false;
    }
    p
}
