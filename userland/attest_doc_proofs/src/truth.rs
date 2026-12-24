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

//! What each line may say, written a second time and plainly: one arm for
//! every state the kernel, the transports and the TPM can answer with, and no
//! arm that takes the rest. A new state does not build until it is given a
//! word here.

use nonos_route_proof::RouteVerdict;

use crate::boots::*;
use crate::proofs::judge::facts::*;
use crate::proofs::judge::signed::{Checked, Signed};
use crate::proofs::judge::state::State::{self, *};
use crate::proofs::judge::step::Item;

pub type Said = (State, &'static str);

/// The kinds of program list, by what is wrong with them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum List {
    Silent,
    Release,
    Rogue,
    Signature,
    Enrolled,
    Linux,
    Starting,
    Grown,
    Empty,
    Full,
}

pub const LISTS: [List; 10] = [
    List::Silent,
    List::Release,
    List::Rogue,
    List::Signature,
    List::Enrolled,
    List::Linux,
    List::Starting,
    List::Grown,
    List::Empty,
    List::Full,
];

pub fn list(l: List) -> Option<Programs> {
    let with = |p: P| programs(&[&CLEAN[..], &[p]].concat());
    Some(match l {
        List::Silent => return None,
        List::Release => programs(&CLEAN),
        List::Rogue => with(P(9, "rogue", 0x19, None)),
        List::Signature => with(P(9, "community", 0x19, Some(255))),
        List::Enrolled => with(P(9, "tool", 0x19, Some(3))),
        List::Linux => with(P(9, "linux", 0, None)),
        List::Starting => programs_aged(&[&CLEAN[..], &[P(9, "app", 0x19, None)]].concat(), 10),
        List::Grown => {
            let mut p = programs(&CLEAN);
            p.listed[1].live.as_mut().unwrap().caps |= 1 << 20;
            p.census.grown = 1;
            p
        }
        List::Empty => programs(&[]),
        List::Full => Programs { full: true, ..programs(&CLEAN) },
    })
}

fn rooted(t: Option<Tree>) -> bool {
    t.is_some_and(|t| t.root != [0; 32])
}

/// Whether the loader that wrote the records was measured, and the word of
/// what it wrote when it was not.
fn heard(l: &Option<Loader>) -> Result<(), &'static str> {
    match l {
        Some(Loader::Measured { .. }) => Ok(()),
        Some(Loader::Refused(_)) => Err("Not covered"),
        Some(Loader::SelfReported { .. } | Loader::NoEvidence | Loader::NotYet) | None => {
            Err("Loader says so")
        }
    }
}

fn told(l: &Option<Loader>, held: Said) -> Said {
    match (held.0, heard(l)) {
        (Proven, Err(word)) => (NotCovered, word),
        _ => held,
    }
}

/// Whose keys the window may name.
fn keys(f: &Facts) -> Keys {
    let path = f.record.is_some_and(|r| r.proof == 2);
    match (f.rollback, f.loader) {
        _ if path => Keys::Development,
        (None | Some(Rollback::Unsaid), _) => Keys::Unsaid,
        (Some(Rollback::Checked { keys: Keys::Release, .. }), Some(Loader::Measured { .. })) => {
            Keys::Release
        }
        (Some(Rollback::Checked { keys: Keys::Development, .. }), _) => Keys::Development,
        (Some(Rollback::Checked { keys: Keys::Release | Keys::Unsaid, .. }), _) => Keys::Unsaid,
    }
}

fn signature(f: &Facts) -> Said {
    let Some(r) = f.record else { return (Unread, "Not readable") };
    let held = match (r.signature, keys(f)) {
        (1, Keys::Development) => (NotCovered, "Development key"),
        (1, _) => (Proven, "Proven"),
        _ => (Failed, "Failed"),
    };
    told(&f.loader, held)
}

fn proof(f: &Facts) -> Said {
    let (Some(r), Some(t)) = (f.record, f.trees) else { return (Unread, "Not readable") };
    let held = match (r.proof, r.attested, t.kernel) {
        (1, 1, k) if rooted(k) => (Proven, "Proven"),
        (2, 1, k) if rooted(k) => (NotCovered, "Path only"),
        (0, 0, None) => (NotChecked, "Not checked"),
        _ => (Failed, "Failed"),
    };
    told(&f.loader, held)
}

fn kernel(f: &Facts, s: &Signed) -> Said {
    let Some(r) = f.record else { return (Unread, "Not readable") };
    if r.kernel == [0; 32] {
        return (NotChecked, "Not checked");
    }
    if signature(f).1 == "Development key" {
        return (NotCovered, "Development key");
    }
    let claimed = r.signature == 1 && r.proof == 1 && r.attested == 1;
    let claimed = claimed && f.trees.is_some_and(|t| rooted(t.kernel));
    if !claimed || heard(&f.loader) == Err("Not covered") {
        return (NotCovered, "Not covered");
    }
    match (s, heard(&f.loader)) {
        (Signed::Checked(c), _) if c.pcr9 != PCR9 => (Failed, "Failed"),
        (_, Ok(())) => (Proven, "Proven"),
        (_, Err(word)) => (NotCovered, word),
    }
}

fn programs_line(l: List, tree: bool, kernel: bool, keys: Keys) -> Said {
    match l {
        List::Silent | List::Full => (Unread, "Not readable"),
        List::Rogue => (Failed, "Failed"),
        List::Empty => (NotChecked, "Not checked"),
        _ if !tree => (NotChecked, "Not checked"),
        List::Signature | List::Enrolled => (NotCovered, "Not all in it"),
        _ if !kernel && keys == Keys::Development => (NotCovered, "Development key"),
        _ if !kernel => (NotCovered, "Not covered"),
        List::Linux => (NotCovered, "Not all in it"),
        List::Starting | List::Grown => (NotChecked, "Not checked"),
        List::Release if keys == Keys::Release => (Proven, "In the release"),
        List::Release => (Proven, "In the signed tree"),
    }
}

fn young(f: &Facts, c: &Checked) -> bool {
    let age = f.now_ms.zip(c.at_ms).and_then(|(now, at)| now.checked_sub(at));
    f.registry == Some(c.registry) && age.is_some_and(|a| a < 300_000)
}

fn document(f: &Facts, s: &Signed) -> Said {
    match s {
        Signed::Checked(c) if young(f, c) => (Proven, "Proven"),
        Signed::Checked(_) => (NotCovered, "Out of date"),
        Signed::Failed(_) | Signed::Malformed => (Failed, "Failed"),
        Signed::Refused => (NotChecked, "No document"),
        Signed::NotAsked | Signed::NoChallenge | Signed::Paced | Signed::Changed => {
            (NotChecked, "Not checked")
        }
    }
}

fn memory(f: &Facts, s: &Signed) -> Said {
    if matches!(s, Signed::Checked(c) if !c.dma_held) {
        return (Failed, "Open");
    }
    match f.dma {
        None => (Unread, "Not readable"),
        Some(Dma::Open) => (Failed, "Open"),
        Some(Dma::Shared) => (NotCovered, "Shared"),
        Some(Dma::Held) if matches!(s, Signed::Checked(c) if young(f, c)) => (Proven, "Confined"),
        Some(Dma::Held) => (Stated, "Not confirmed"),
    }
}

/// The transport of a route counts when its program is a pass.
fn route(f: &Facts, l: List) -> Said {
    match f.route {
        RouteVerdict::Anonymous(_) => match l {
            List::Silent | List::Empty => (NotCovered, "Not covered"),
            List::Release
            | List::Rogue
            | List::Signature
            | List::Enrolled
            | List::Linux
            | List::Starting
            | List::Grown
            | List::Full => (Proven, "Route checked"),
        },
        RouteVerdict::Exposed => (Failed, "Not private"),
        RouteVerdict::NotEstablished(..) => (NotChecked, "Not up"),
        RouteVerdict::Unknown => (Unread, "Not readable"),
    }
}

fn authority(f: &Facts) -> Said {
    let Some(live) = f.live.as_ref().filter(|l| !l.is_empty()) else {
        return (Unread, "Not readable");
    };
    let any = |held| live.iter().any(|c| c.holds == held);
    match (any(Some(false)), any(None)) {
        (true, _) => (Failed, "Failed"),
        (false, true) => (Unread, "Not readable"),
        (false, false) => (Proven, "Holds"),
    }
}

/// The state and the word of `item`. Nothing is a pass over a kernel that is
/// not one.
pub fn said(item: Item, f: &Facts, l: List, s: &Signed) -> Said {
    let sound = kernel(f, s).0 == Proven;
    let held = match item {
        Item::Loader => match f.loader {
            Some(Loader::Measured { .. }) => (Proven, "Proven"),
            Some(Loader::SelfReported { .. }) => (NotCovered, "Not measured"),
            Some(Loader::Refused(_)) => (Failed, "Failed"),
            Some(Loader::NoEvidence | Loader::NotYet) => (NotChecked, "Not checked"),
            None => (Unread, "Not readable"),
        },
        // What lies under the kernel is judged before it.
        Item::Signature => return signature(f),
        Item::Rollback => match f.rollback {
            None => (Unread, "Not readable"),
            Some(Rollback::Unsaid) => (NotChecked, "Not reported"),
            Some(Rollback::Checked { keeper: Keeper::Nobody, .. }) => (NotChecked, "No floor"),
            Some(Rollback::Checked { index, floor, .. }) if index < floor => (Failed, "Failed"),
            Some(Rollback::Checked { keeper: Keeper::Disk, .. }) => (NotCovered, "Disk only"),
            Some(Rollback::Checked { keeper: Keeper::Tpm, .. }) => (Proven, "Proven"),
        },
        Item::Proof => return proof(f),
        Item::Kernel => kernel(f, s),
        Item::Programs => {
            programs_line(l, f.trees.is_some_and(|t| rooted(t.capsule)), sound, keys(f))
        }
        Item::Document => document(f, s),
        Item::Route => route(f, l),
        Item::Memory => memory(f, s),
        Item::Kept => match f.keeps {
            Some(true) => (Stated, "Kept"),
            Some(false) => (Stated, "Nothing kept"),
            None => (Unread, "Not readable"),
        },
        Item::Authority => authority(f),
    };
    match held {
        (Proven, _) if !sound => (NotCovered, "Not covered"),
        other => other,
    }
}

/// The one title each boot may have.
pub fn title(f: &Facts, l: List, s: &Signed) -> &'static str {
    let is = |item| said(item, f, l, s);
    let chain =
        [Item::Loader, Item::Signature, Item::Rollback, Item::Proof, Item::Kernel, Item::Programs];
    let failed = |item: &Item| is(*item).0 == Failed;
    if chain.iter().chain(&[Item::Document]).any(failed) {
        return "A check failed on this boot.";
    }
    if failed(&Item::Memory) {
        return "Device memory is open on this machine.";
    }
    if is(Item::Signature).1 == "Development key" {
        return "This machine runs on development keys, not a release.";
    }
    let release = keys(f) == Keys::Release;
    match (is(Item::Kernel), is(Item::Programs)) {
        ((Proven, _), (Proven, _)) if is(Item::Document).0 == Proven => match release {
            true => "This machine runs a proven kernel and only release programs.",
            false => "This machine runs a proven kernel and only programs it checked.",
        },
        ((Proven, _), (Proven, _)) => match release {
            true => "The kernel is proven and every program is in the release.",
            false => "The kernel is proven and every program was checked.",
        },
        ((Proven, _), (_, "Not all in it")) => match release {
            true => "The kernel is proven. Not every program is in the release.",
            false => "The kernel is proven. Not every program is in the signed tree.",
        },
        ((Proven, _), _) => "The kernel is proven. The programs could not all be checked.",
        ((_, "Loader says so"), _) if f.loader.is_some() => {
            "The loader says this is proven. Nothing measured the loader."
        }
        _ => "This boot is not proven.",
    }
}
