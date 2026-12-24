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

//! Every line in every state against the table of what it may say (`truth`),
//! and every program of a list against its own.

use nonos_route_proof::{Network, RouteVerdict, Stale};

use crate::boots::*;
use crate::proofs::judge::facts::*;
use crate::proofs::judge::signed::{Checked, Signed};
use crate::proofs::judge::state::State::{self, *};
use crate::proofs::judge::verdict::Tone;
use crate::truth::{list, said, title, List, LISTS};

fn loaders() -> [Option<Loader>; 6] {
    let (measurement, tree) = (LOADER, tree([0x66; 32]));
    [
        None,
        Some(Loader::Measured { measurement, tree }),
        Some(Loader::SelfReported { measurement, tree }),
        Some(Loader::Refused(3)),
        Some(Loader::NoEvidence),
        Some(Loader::NotYet),
    ]
}

fn records() -> Vec<Option<Record>> {
    let mut all = vec![None];
    for proof in [0, 1, 2, 3] {
        for signature in [0, 1, 2] {
            for attested in [0, 1] {
                for kernel in [KERNEL, [0; 32]] {
                    all.push(Some(Record { proof, signature, attested, secure_boot: 1, kernel }));
                }
            }
        }
    }
    all
}

fn trees() -> Vec<Option<Trees>> {
    let of = |root| [None, Some(tree([0; 32])), Some(tree(root))];
    let mut all = vec![None];
    for kernel in of(KERNEL_ROOT) {
        all.extend(of(PROGRAM_ROOT).map(|capsule| Some(Trees { kernel, capsule })));
    }
    all
}

fn answers() -> Vec<Signed> {
    let with = |c| with_doc(c);
    vec![
        Signed::NotAsked,
        Signed::NoChallenge,
        Signed::Paced,
        Signed::Refused,
        Signed::Malformed,
        Signed::Changed,
        Signed::Failed("the signature"),
        signed(),
        with(Checked { pcr9: [1; 32], ..checked() }),
        with(Checked { pcr9: [0; 32], ..checked() }),
        with(Checked { registry: [1; 32], ..checked() }),
        with(Checked { at_ms: Some(NOW - 300_000), ..checked() }),
        with(Checked { dma_held: false, ..checked() }),
        with(Checked { dma_held: false, registry: [1; 32], ..checked() }),
    ]
}

fn hold(f: &Facts, l: List, s: &Signed) -> Tone {
    let b = judged(f, s);
    for step in b.steps() {
        assert_eq!(
            (step.state, step.word),
            said(step.item, f, l, s),
            "{:?} {f:?} {s:?}",
            step.item
        );
    }
    assert_eq!(b.verdict.title, title(f, l, s), "{f:?} {s:?}");
    b.verdict.tone
}

#[test]
fn the_boot_says_what_the_table_allows_in_every_state() {
    let mut whole = 0;
    for l in LISTS {
        let f = Facts { programs: list(l), ..good() };
        for loader in loaders() {
            for record in records() {
                for trees in trees() {
                    let f = Facts { loader, record, trees, ..f.clone() };
                    for s in answers() {
                        whole += u32::from(hold(&f, l, &s) == Tone::Proven);
                    }
                }
            }
        }
    }
    assert_eq!(whole, 1, "one boot of all these has the best title");
}

#[test]
fn the_machine_says_what_the_table_allows_in_every_state() {
    let routes = [
        RouteVerdict::Anonymous(Network::Tor),
        RouteVerdict::Anonymous(Network::Nym),
        RouteVerdict::Exposed,
        RouteVerdict::NotEstablished(Network::Tor, Stale::Old),
        RouteVerdict::NotEstablished(Network::Nym, Stale::NoReport),
        RouteVerdict::Unknown,
    ];
    let live = |a, b| {
        let one = |holds| Live { claim: "one", broken: "It is broken.", holds, found: 1 };
        Some(vec![one(a), one(b)])
    };
    let settled = [Some(true), Some(false), None];
    let mut lives = vec![None, Some(Vec::new())];
    lives.extend(settled.iter().flat_map(|a| settled.iter().map(move |b| live(*a, *b))));
    let development = Record { proof: 2, ..RECORD };
    for l in LISTS {
        for record in [Some(RECORD), Some(development), None] {
            for s in answers() {
                for dma in [None, Some(Dma::Held), Some(Dma::Shared), Some(Dma::Open)] {
                    for now_ms in [Some(NOW), None] {
                        let f = Facts { record, dma, now_ms, programs: list(l), ..good() };
                        hold(&f, l, &s);
                        for route in routes {
                            hold(&Facts { route, ..f.clone() }, l, &s);
                        }
                        for live in &lives {
                            hold(&Facts { live: live.clone(), ..f.clone() }, l, &s);
                        }
                        for keeps in settled {
                            hold(&Facts { keeps, ..f.clone() }, l, &s);
                        }
                    }
                }
            }
        }
    }
}

/// What the row of a listed program may say, and over a kernel not proven.
fn row(authority: u8, runs: bool, grew: bool, kernel: bool) -> (State, &'static str) {
    match (runs, authority) {
        (false, _) => (NotCovered, "Not running"),
        (true, 255) => (NotCovered, "Signature only"),
        (true, 1..=254) => (NotCovered, "Enrolled here"),
        (true, 0) if grew => (NotCovered, "Holds more"),
        (true, 0) if !kernel => (NotCovered, "Not covered"),
        (true, 0) => (Proven, "In the release"),
    }
}

#[test]
fn a_program_is_a_pass_only_in_the_release_and_as_it_was_admitted() {
    for authority in 0..=255 {
        for (runs, grown) in [(false, false), (true, false), (true, true)] {
            for kernel in [true, false] {
                let mut p = programs(&[P(2, "x", 0x19, Some(authority))]);
                let live = p.listed[1].live.take();
                p.listed[1].live = live.filter(|_| runs);
                if let (Some(n), true) = (&mut p.listed[1].live, grown) {
                    n.caps |= 2;
                }
                let record = Some(RECORD).filter(|_| kernel);
                let b = judged(&Facts { programs: Some(p), record, ..good() }, &signed());
                let r = b.programs.iter().find(|r| r.pid == 2).unwrap();
                assert_eq!((r.state, r.word), row(authority, runs, grown, kernel), "{authority}");
            }
        }
    }
    for (name, caps, ms, want) in [
        ("init", 0x7FFF, 60_000, (NotCovered, "In the kernel")),
        ("linux", 0, 60_000, (NotCovered, "No authority")),
        ("app", 0x19, 10, (NotChecked, "Starting")),
        ("rogue", 0x19, 60_000, (Failed, "Not admitted")),
    ] {
        let pid = if name == "init" { 1 } else { 9 };
        let p = programs_aged(&[P(pid, name, caps, None)], ms);
        let b = judged(&Facts { programs: Some(p), ..good() }, &signed());
        let r = b.programs.iter().find(|r| r.pid == pid).unwrap();
        assert_eq!((r.state, r.word), want);
    }
}

#[test]
fn every_key_class_says_what_the_table_allows() {
    let classes = [Keys::Unsaid, Keys::Release, Keys::Development];
    let rollbacks = classes.map(|k| Some(held(k))).into_iter();
    let mut whole = Vec::new();
    for rollback in rollbacks.chain([Some(Rollback::Unsaid), None]) {
        for l in LISTS {
            for loader in loaders() {
                for record in records() {
                    for s in answers() {
                        let f = Facts { loader, record, rollback, programs: list(l), ..good() };
                        if hold(&f, l, &s) == Tone::Proven {
                            whole.push(rollback);
                        }
                    }
                }
            }
        }
    }
    let best = [Some(held(Keys::Unsaid)), Some(HELD), Some(Rollback::Unsaid), None];
    assert_eq!(whole, best, "a development key has no best title");
}
