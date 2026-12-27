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

//! The boot chain up to the kernel. Each rule reads what the kernel holds
//! for this boot and never assumes a check that no record names.

use alloc::format;
use alloc::string::{String, ToString};

use super::facts::{Facts, Keeper, Keys, Loader, Record, Rollback, Tree};
use super::signed::Signed;
use super::state::State::{Failed, NotChecked, NotCovered, Proven, Unread};
use super::step::{Item, Step};
use super::text::{hex, short};

/// The loader verified a STARK proof of the kernel, or the tree path alone.
pub const STARK: u8 = 1;
pub const PATH_ONLY: u8 = 2;

const SILENT: &str = "The kernel did not answer, so nothing is claimed.";

fn enrolled(step: Step, measurement: &[u8; 32], tree: &Tree) -> Step {
    step.value("Loader measurement", hex(measurement))
        .value("Signed boot root", hex(&tree.root))
        .value("Root epoch", tree.epoch.to_string())
}

/// The kernel checked the loader that started it.
pub fn loader(f: &Facts) -> Step {
    let step = |state, result: &str, why: &str| Step::new(Item::Loader, state, result, why);
    match &f.loader {
        Some(Loader::Measured { measurement, tree }) => {
            let why = "The TPM measured the loader before it ran, and the kernel found that \
                       measurement in the signed boot tree.";
            enrolled(step(Proven, &short(measurement), why), measurement, tree)
        }
        Some(Loader::SelfReported { measurement, tree }) => {
            let why = "The loader file is in the signed boot tree, but no TPM measured what \
                       ran. The kernel has only the word of the loader.";
            let step = step(NotCovered, &short(measurement), why).worded("Not measured");
            enrolled(step, measurement, tree)
        }
        Some(Loader::Refused(code)) => {
            let why = "The kernel had evidence about its loader and refused it.";
            step(Failed, &format!("refused, code {code}"), why)
                .value("Refusal code", code.to_string())
        }
        Some(Loader::NoEvidence) => {
            let why = "No boot root or loader trailer reached the kernel, so it had nothing \
                       to check the loader with.";
            step(NotChecked, "no evidence", why)
        }
        Some(Loader::NotYet) => step(NotChecked, "", "The kernel has not run this check yet."),
        None => step(Unread, "", SILENT),
    }
}

/// The word of a line that has only what the loader wrote down.
pub const LOADER_SAYS: &str = "Loader says so";
/// The word of a line on a kernel that a development key signed.
pub const DEVELOPMENT: &str = "Development key";

/// Why the records of the loader do not count, or `None` when the TPM
/// measured the loader that wrote them.
fn unheard(f: &Facts) -> Option<(&'static str, &'static str)> {
    match f.loader {
        Some(Loader::Measured { .. }) => None,
        Some(Loader::Refused(_)) => Some((
            NotCovered.word(),
            "The loader recorded this, and the kernel refused the loader.",
        )),
        Some(Loader::SelfReported { .. } | Loader::NoEvidence) => {
            Some((LOADER_SAYS, "The loader recorded this, and nothing measured the loader."))
        }
        Some(Loader::NotYet) | None => {
            Some((LOADER_SAYS, "The loader recorded this. Which loader ran is not known yet."))
        }
    }
}

/// `step` when the loader that recorded it was measured.
fn heard(f: &Facts, step: Step) -> Step {
    match unheard(f) {
        Some((word, why)) if step.proven() => {
            Step { state: NotCovered, reason: why.into(), ..step }.worded(word)
        }
        _ => step,
    }
}

pub fn signature(f: &Facts) -> Step {
    let step = |state, result: &str, why: &str| Step::new(Item::Signature, state, result, why);
    let Some(r) = &f.record else { return step(Unread, "", SILENT) };
    let said = match (r.signature, f.keys()) {
        (1, Keys::Development) => {
            let why = "A development key signed this kernel. It is not the key of a release.";
            step(NotCovered, "key in the loader", why).worded(DEVELOPMENT)
        }
        (1, Keys::Unsaid) => {
            let why = "The loader checked the signature of the kernel image and did not say \
                       whose key it is.";
            step(Proven, "key in the loader", why)
        }
        (1, Keys::Release) => {
            let why = "The loader checked the signature of the kernel image before it started it.";
            step(Proven, "key in the loader", why)
        }
        _ => step(Failed, "no valid signature", "The loader recorded no valid kernel signature."),
    };
    heard(f, said)
}

/// What the loader compared before it started this kernel. It holds only
/// against the floor of a TPM: a disk can be put back.
pub fn rollback(f: &Facts) -> Step {
    let step = |state, result: &str, why: &str| Step::new(Item::Rollback, state, result, why);
    let (keeper, index, floor) = match f.rollback {
        Some(Rollback::Checked { keeper, index, floor, .. }) => (keeper, index, floor),
        Some(Rollback::Unsaid) => {
            let why = "The loader handed over no result of its rollback check.";
            return step(NotChecked, "", why).worded("Not reported");
        }
        None => return step(Unread, "", SILENT),
    };
    let compared = format!("{index}, floor {floor}");
    let said = match keeper {
        Keeper::Nobody => {
            let why = "This machine keeps no rollback floor, so an older signed kernel would \
                       start too.";
            return step(NotChecked, &index.to_string(), why)
                .worded("No floor")
                .value("Rollback index", index.to_string());
        }
        _ if index < floor => {
            let why = "This kernel is older than one that already ran here.";
            step(Failed, &compared, why)
        }
        Keeper::Disk => {
            let why = "The floor is kept on the disk alone, and a disk can be put back.";
            step(NotCovered, &compared, why).worded("Disk only")
        }
        Keeper::Tpm => {
            let why = "The rollback index of this kernel is not below the floor the TPM kept \
                       when it started.";
            step(Proven, &compared, why)
        }
    };
    said.value("Rollback index", index.to_string())
        .value("Floor before this start", floor.to_string())
}

fn kernel_tree(f: &Facts) -> Option<Tree> {
    f.trees.and_then(|t| t.kernel).filter(|t| t.root != [0; 32])
}

pub fn proof(f: &Facts) -> Step {
    let step = |state, result: &str, why: &str| Step::new(Item::Proof, state, result, why);
    let (Some(r), Some(trees)) = (&f.record, &f.trees) else { return step(Unread, "", SILENT) };
    let said = match (r.proof, r.attested, kernel_tree(f)) {
        (STARK, 1, Some(t)) => {
            let (result, why) = stark_said(f.format, &t);
            rooted(step(Proven, &result, why), &t)
        }
        (PATH_ONLY, 1, Some(t)) => {
            let why = "This is a development kernel. The loader checked its place in the tree \
                       and no STARK proof came with it.";
            rooted(step(NotCovered, &short(&t.root), why).worded("Path only"), &t)
        }
        (0, 0, None) if trees.kernel.is_none() => {
            step(NotChecked, "none", "The loader recorded no proof of the kernel in this boot.")
        }
        _ => step(
            Failed,
            "records disagree",
            "The records of this boot contradict each other about the proof of the kernel.",
        ),
    };
    heard(f, said)
}

/// The result column and the reason of a verified STARK: the format its
/// header names, so a format 7 proof, still accepted by the gates, is seen.
fn stark_said(format: Option<u8>, t: &Tree) -> (String, &'static str) {
    let said = "The loader verified a STARK proof that this kernel is in the signed tree.";
    match format {
        Some(8) => (format!("format 8, {}", short(&t.root)), said),
        Some(7) => (
            format!("format 7, {}", short(&t.root)),
            "The loader verified a STARK proof that this kernel is in the signed tree, in \
             format 7: about 78 provable bits, below the 100 of format 8.",
        ),
        _ => (short(&t.root), said),
    }
}

fn rooted(step: Step, t: &Tree) -> Step {
    step.value("Kernel tree root", hex(&t.root)).value("Root epoch", t.epoch.to_string())
}

/// The kernel itself: proven only on top of its signature and its proof, and
/// held against the value the TPM signed when there is one.
pub fn kernel(f: &Facts, signed: &Signed, pcr9: impl Fn(&Record, &Tree) -> [u8; 32]) -> Step {
    let step = |state, result: &str, why: &str| Step::new(Item::Kernel, state, result, why);
    let Some(r) = &f.record else { return step(Unread, "", SILENT) };
    if r.kernel == [0; 32] {
        return step(NotChecked, "", "The loader handed over no measurement of the kernel.");
    }
    let shown = |s: Step| s.value("Kernel measurement (BLAKE3)", hex(&r.kernel));
    let short = short(&r.kernel);
    let under = [signature(f), proof(f)];
    let says = under.iter().all(|s| s.word == LOADER_SAYS);
    if !says && !under.iter().all(Step::proven) {
        if under[0].word == DEVELOPMENT {
            let why = "A development key signed this kernel, so it is not a release.";
            return shown(step(NotCovered, &short, why).worded(DEVELOPMENT));
        }
        let why = "The measurement is the one the loader took. It counts as proven only when \
                   the signature and the STARK proof both hold.";
        return shown(step(NotCovered, &short, why));
    }
    // The register is read first: one that disagrees is a failure whoever
    // measured the loader.
    let register = match (signed, kernel_tree(f)) {
        (Signed::Checked(c), Some(t)) => Some((c.pcr9, c.pcr9 == pcr9(r, &t))),
        _ => None,
    };
    let (state, why) = match register {
        Some((_, false)) => {
            (Failed, "Register 9 of the TPM does not hold the value this kernel gives.")
        }
        _ if says => {
            (NotCovered, "The signature and the STARK proof are on the word of the loader alone.")
        }
        Some((_, true)) => (
            Proven,
            "The signature and the STARK proof are over this measurement, and the TPM signed \
             the same one.",
        ),
        None => (Proven, "The signature and the STARK proof are both over this measurement."),
    };
    let said = shown(step(state, &short, why));
    let said = if state == NotCovered { said.worded(LOADER_SAYS) } else { said };
    match register {
        Some((held, _)) => said.value("TPM register 9", hex(&held)),
        None => said,
    }
}
