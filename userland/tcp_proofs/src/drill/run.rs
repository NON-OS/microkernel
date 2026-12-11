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
//! One packetdrill script run against net.tcp on the host. Time runs as the
//! script says: before each step the clock moves to its time and the
//! the timers of the capsule run. The segments of the peer go in with its sequence
//! numbers counted from 0 and the stack from the first it sent; every
//! segment the stack sends must be the next the script expects, and one it
//! sends that the script does not expect fails the run.

use std::collections::{BTreeMap, VecDeque};
use std::string::String;
use std::vec::Vec;

use super::calls::{make, Done};
use super::drive::Run;
use super::pkt;
use super::script::{self, At, Kind};
use crate::peer::{fresh, set_auto, state_of, Auto};

#[derive(Clone, Debug, PartialEq)]
pub enum Verdict {
    Pass,
    /// TCP fields all matched; the window of the stack or option choices
    /// differ where the script names them.
    PassCore(Vec<String>),
    Fail(String),
    NotApplicable(String),
}

const ESTABLISHED: u8 = 3;

/// A failure with the window of the stack and option choices that came
/// before it: a window the stack never scaled, say, can be what the script
/// then expects differently.
fn after(e: String, diffs: &[String]) -> String {
    if diffs.is_empty() {
        e
    } else {
        format!("{e} (after the stack's own choices: {})", diffs.join("; "))
    }
}

/// Run the script `text` against a fresh capsule.
pub fn run(text: &str) -> Verdict {
    let steps = match script::read(text) {
        Ok(s) => s,
        Err(e) => return Verdict::NotApplicable(e),
    };
    let mut pkts = BTreeMap::new();
    for s in &steps {
        if let Kind::In(p) | Kind::Out(p) = &s.kind {
            match pkt::read(p) {
                Ok(p) => pkts.insert(s.line, p),
                Err(e) => return Verdict::NotApplicable(format!("line {}: {e}", s.line)),
            };
        }
    }
    let _g = fresh();
    set_auto(Auto { answer_syn: false, answer_synack: false, mss: None, refuse: None, forged_rst: None });
    let mut r = Run { queue: VecDeque::new(), local: None, diffs: Vec::new() };
    let (mut t, mut fds) = (0.0, BTreeMap::new());
    let ended = |h: u32| state_of(h).is_some_and(|s| s != ESTABLISHED);
    // Calls that block, waiting for the peer: (line, name, args, ret).
    let mut waiting: Vec<(usize, String, String, String)> = Vec::new();
    for s in &steps {
        t = match s.at {
            At::Abs(a) => a,
            At::Rel(d) => t + d,
        };
        r.advance(t);
        let done = match &s.kind {
            Kind::Out(_) => r.expect(&pkts[&s.line], s.line),
            other => match r.queue.pop_front() {
                Some(extra) => Err(format!("line {}: sent before it was expected: {extra:?}", s.line)),
                None => match other {
                    Kind::In(_) => r.feed(&pkts[&s.line], s.line),
                    Kind::Call { name, args, ret } => match make(&mut fds, name, args, ret, &ended) {
                        Done::Ok => Ok(()),
                        Done::Blocks if s.blocks => {
                            waiting.push((s.line, name.clone(), args.clone(), ret.clone()));
                            Ok(())
                        }
                        Done::Blocks => Err(format!("line {}: {name} would block, the script has it return at once", s.line)),
                        Done::Fail(e) => Err(format!("line {}: {e}", s.line)),
                        Done::NotApplicable(e) => return Verdict::NotApplicable(format!("line {}: {e}", s.line)),
                    },
                    Kind::Out(_) => unreachable!(),
                },
            },
        };
        if let Err(e) = done {
            return Verdict::Fail(after(e, &r.diffs));
        }
        // A blocked call tried again once the segments of the step are in.
        let mut still = Vec::new();
        for (line, name, args, ret) in waiting.drain(..) {
            match make(&mut fds, &name, &args, &ret, &ended) {
                Done::Ok => {}
                Done::Blocks => still.push((line, name, args, ret)),
                Done::Fail(e) => return Verdict::Fail(format!("line {line}: {e}")),
                Done::NotApplicable(e) => return Verdict::NotApplicable(format!("line {line}: {e}")),
            }
        }
        waiting = still;
    }
    r.advance(t + 0.01);
    if let Some(extra) = r.queue.pop_front() {
        return Verdict::Fail(format!("sent after the script's end: {extra:?}"));
    }
    if let Some((line, name, ..)) = waiting.first() {
        return Verdict::Fail(format!("line {line}: {name} blocked to the script's end"));
    }
    if r.diffs.is_empty() { Verdict::Pass } else { Verdict::PassCore(r.diffs) }
}
