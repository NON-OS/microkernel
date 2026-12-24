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

//! The programs: each one that runs, and the line over all of them.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::super::census::marks::AUTHORITY_PUBLISHER;
use super::super::census::rule::grew;
use super::super::firmware::{is_firmware, FIRMWARE_LABEL};
use super::chain::DEVELOPMENT;
use super::facts::{Keys, Listed, Named, Outside, Programs, Tree, Unlisted};
use super::state::State::{self, Failed, NotChecked, NotCovered, Proven, Stated, Unread};
use super::step::{Item, Step};
use super::text::{after_boot, count, hex};

/// The word of a program the kernel found in the tree of the release, and of
/// the line over them when all are.
pub const IN_RELEASE: &str = "In the release";
/// The same when the keys of that tree were not said to be the ones of a
/// release.
pub const IN_TREE: &str = "In the signed tree";
/// The word of that line when a program runs that is not in it.
pub const OUTSIDE: &str = "Not all in it";

/// One line of the program list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub pid: u32,
    pub name: String,
    pub state: State,
    pub word: &'static str,
    pub reason: &'static str,
    pub measurement: Option<[u8; 32]>,
    /// What it holds now, or `None` when it does not run.
    pub caps: Option<u64>,
    /// What it was admitted with, when it was.
    pub admitted: Option<u64>,
    pub started: Option<String>,
}

/// Every program, the ones that need a look first, then in pid order.
pub fn rows(p: &Programs, kernel_proven: bool, keys: Keys) -> Vec<Row> {
    let mut rows: Vec<Row> = p.listed.iter().map(|l| listed(l, kernel_proven, keys)).collect();
    rows.extend(p.unlisted.iter().map(unlisted));
    rows.sort_by_key(|r| (r.state != Failed, r.pid));
    rows
}

fn name(n: Option<&Named>, pid: u32) -> String {
    match n.map(|n| String::from_utf8_lossy(&n.name).to_string()) {
        Some(s) if !s.is_empty() => s,
        _ => format!("pid {pid}"),
    }
}

fn started(n: Option<&Named>) -> Option<String> {
    n.and_then(|n| n.started_ms).map(after_boot)
}

fn listed(l: &Listed, kernel_proven: bool, keys: Keys) -> Row {
    let (state, word, reason) = admission(l, kernel_proven, keys);
    let name = if is_firmware(l.pid) {
        String::from_utf8_lossy(FIRMWARE_LABEL).to_string()
    } else {
        name(l.live.as_ref(), l.pid)
    };
    Row {
        pid: l.pid,
        name,
        state,
        word,
        reason,
        measurement: Some(l.measurement),
        caps: l.live.as_ref().map(|n| n.caps),
        admitted: Some(l.caps),
        started: started(l.live.as_ref()),
    }
}

/// The word of what the kernel found in its tree.
fn found(keys: Keys) -> &'static str {
    match keys {
        Keys::Release => IN_RELEASE,
        Keys::Unsaid | Keys::Development => IN_TREE,
    }
}

/// The same inside a sentence.
fn inside(keys: Keys) -> &'static str {
    match keys {
        Keys::Release => "in the release",
        Keys::Unsaid | Keys::Development => "in the signed tree",
    }
}

fn admission(l: &Listed, kernel_proven: bool, keys: Keys) -> (State, &'static str, &'static str) {
    if is_firmware(l.pid) {
        return (
            Stated,
            "Measured",
            "Not a program. The kernel measured the tables of the firmware before it ran any of \
             their code. No signed tree lists them, so there is nothing to prove them against.",
        );
    }
    let Some(live) = &l.live else {
        let why = "The kernel admitted it, and it is not in the process table now.";
        return (NotCovered, "Not running", why);
    };
    if l.authority == AUTHORITY_PUBLISHER {
        let why = "The signature of its publisher let it run. It is not in the signed tree.";
        return (NotCovered, "Signature only", why);
    }
    if l.authority != 0 {
        let why = "A person let this program in on this machine. It is not in the signed tree.";
        return (NotCovered, "Enrolled here", why);
    }
    if grew(l.caps, live.caps) {
        let why = "It holds a capability now that the kernel did not admit it with.";
        return (NotCovered, "Holds more", why);
    }
    if !kernel_proven {
        let why = "The kernel admitted it, but the kernel itself is not proven on this boot.";
        return (NotCovered, "Not covered", why);
    }
    let why = "Before it ran, the kernel measured it and found it in the signed tree, \
               with the capabilities it holds. No STARK proof covers a program.";
    (Proven, found(keys), why)
}

fn unlisted(u: &Unlisted) -> Row {
    let (state, word, reason) = match u.why {
        Outside::Init => (
            NotCovered,
            "In the kernel",
            "It starts inside the kernel image, so the measurement of the kernel covers its \
             bytes. The kernel keeps no entry of its own for it.",
        ),
        Outside::Guest => (
            NotCovered,
            "No authority",
            "A Linux program. It holds no capability and reaches the system only through the \
             program that hosts it. Nothing measured it.",
        ),
        Outside::Starting => (NotChecked, "Starting", "It started less than a second ago."),
        Outside::Unadmitted => (
            Failed,
            "Not admitted",
            "It holds capabilities and the kernel has no record of admitting it.",
        ),
    };
    Row {
        pid: u.pid,
        name: name(Some(&u.named), u.pid),
        state,
        word,
        reason,
        measurement: None,
        caps: Some(u.caps),
        admitted: None,
        started: started(Some(&u.named)),
    }
}

/// The line over all of them: a pass only when a proven kernel found every
/// program in the signed tree and the list is whole.
pub fn step(p: Option<&Programs>, tree: Option<&Tree>, kernel_proven: bool, keys: Keys) -> Step {
    let step = |state, result: &str, why: &str| Step::new(Item::Programs, state, result, why);
    let Some(p) = p else {
        return step(Unread, "", "The list of programs could not be read whole.");
    };
    let c = &p.census;
    let shown = |s: Step| match tree {
        Some(t) => s
            .value("Program tree root", hex(&t.root))
            .value("Root epoch", t.epoch.to_string())
            .value("Running", count(c.running as usize, "program")),
        None => s.value("Running", count(c.running as usize, "program")),
    };
    let all = count(c.admitted as usize, "program");
    let (state, result, why) = if c.unadmitted > 0 {
        let n = count(c.unadmitted as usize, "program");
        (Failed, format!("{n} not admitted"), "A program holds authority nobody admitted.")
    } else if p.full {
        (Unread, all, "The list is full, so more programs may run than it names.")
    } else if c.admitted == 0 {
        (NotChecked, String::from("none"), "The kernel lists no admitted program.")
    } else if tree.is_none() {
        (NotChecked, all, "The kernel checked no program against a tree in this boot.")
    } else if c.signed_only > 0 || c.enrolled > 0 {
        let why = if c.signed_only > 0 {
            "Not every program is in the signed tree. Some run on the signature of their publisher."
        } else {
            "Not every program is in the signed tree. A person let some in on this machine."
        };
        (NotCovered, format!("{} of {} {}", c.vendor, c.admitted, inside(keys)), why)
    } else if !kernel_proven && keys == Keys::Development {
        let why = "The kernel admitted every program, and a development key signed that kernel.";
        (NotCovered, all, why)
    } else if !kernel_proven {
        let why = "The kernel admitted every program, but the kernel itself is not proven.";
        (NotCovered, all, why)
    } else if c.sandboxed > 0 {
        let n = count(c.sandboxed as usize, "Linux program");
        let why = "Every program with authority is in the signed tree. A Linux program without \
                   any was not measured.";
        (NotCovered, format!("{all}, and {n}"), why)
    } else if c.grown > 0 {
        (NotChecked, all, "A program holds a capability the kernel did not admit it with.")
    } else if c.starting > 0 {
        (NotChecked, all, "A program is starting now and has no entry yet.")
    } else {
        let why = "Before each program ran, the kernel measured it and found it in the \
                   signed tree. No STARK proof covers a program.";
        (Proven, all, why)
    };
    let outside = c.signed_only + c.enrolled > 0 || (kernel_proven && c.sandboxed > 0);
    let said = step(state, &result, why);
    shown(match state {
        Proven => said.worded(found(keys)),
        NotCovered if outside => said.worded(OUTSIDE),
        NotCovered if keys == Keys::Development => said.worded(DEVELOPMENT),
        _ => said,
    })
}
