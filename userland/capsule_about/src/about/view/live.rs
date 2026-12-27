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

//! The page of Check it yourself: what ran, in what time, over what
//! statement; or what is missing for it to run, the smallest safe way to
//! close that, and the same check on another computer meanwhile.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use nonos_boot_check::{BootError, Slot};

use super::page::{Block, Page};
use crate::about::data::proofs::judge::facts::{Facts, Keys};
use crate::about::data::proofs::judge::state::State;
use crate::about::data::proofs::judge::text::hex;
use crate::about::data::proofs::live::{as_it_must, Live, Missing, Ran};

pub const TITLE: &str = "Check it yourself";

const AUTHORITY: &str = "The kernel serves kernel.bin and the loader trailer through \
    MkInstallSource only to a program holding DeviceEnum. This window holds 0x80001819, \
    without it, so nothing was verified here.";
const SMALLEST: &str = "Let the kernel serve the kernel trailer and the loader trailer, read \
    only, to a program holding AttestRead, which this window holds. That changes what the \
    kernel serves, so it waits for that decision; until then the window says this.";
const ELSEWHERE: &str = "Mount the boot medium on another computer and run, from the NØNOS \
    source tree, the same check the loader and the kernel ran:";
const EXPORT: &str = "One file with the statement, the proof and the facts (NBEX1, checked by \
    nonos-proof-verify boot FILE) is about 113 KB with a format 8 proof. This window may write \
    no file and the clipboard takes 64 KiB, so it does not leave the window yet.";

fn slot_word(s: Slot) -> &'static str {
    match s {
        Slot::Kernel => "Kernel",
        Slot::Loader => "Loader",
    }
}

fn labels(s: Slot) -> [&'static str; 4] {
    match s {
        Slot::Kernel => ["Kernel", "Kernel statement", "Kernel words", "Kernel proof"],
        Slot::Loader => ["Loader", "Loader statement", "Loader words", "Loader proof"],
    }
}

fn outcome(r: &Ran) -> String {
    let took =
        r.ms.map_or_else(|| String::from("time not read"), |ms| format!("{ms} ms on this machine"));
    match r.held {
        Ok(()) => format!("verified, {took}"),
        Err(BootError::Proof(code)) => {
            format!("refused by the STARK verifier (code {code}), {took}")
        }
        Err(e) => format!("refused before the proof: {e:?}, {took}"),
    }
}

fn ran_blocks(r: &Ran) -> Vec<Block> {
    let [what, statement, words, proof] = labels(r.statement.slot);
    let s = &r.statement;
    let format = r.format.map_or_else(|| String::from("no proof"), |f| format!("format {f}"));
    let words_text: Vec<String> = s.words.iter().map(|w| format!("{w:016x}")).collect();
    let mut b = vec![
        Block::Value(what, outcome(r)),
        Block::Value(
            statement,
            format!(
                "measurement {} is enrolled under root {} at epoch {}",
                hex(&s.measurement),
                hex(&s.root),
                s.epoch
            ),
        ),
        Block::Value(words, words_text.join(" ")),
        Block::Value(proof, format!("{format}, {} bytes", r.proof_bytes)),
    ];
    if let Some(at) = r.changed_at {
        b.push(Block::Value(
            "Byte changed",
            format!("offset {at} of the trailer, inside the proof"),
        ));
    }
    b
}

/// The root a command names: the committed file under the release keys,
/// the root itself otherwise.
fn root_arg(keys: Keys, file: &str, root: Option<[u8; 32]>) -> String {
    match (keys, root) {
        (Keys::Release, _) => String::from(file),
        (_, Some(r)) => format!("ROOT (32 bytes: {})", hex(&r)),
        (_, None) => String::from("ROOT"),
    }
}

fn elsewhere(f: Option<&Facts>, keys: Keys) -> Vec<Block> {
    let kernel = f.and_then(|f| f.trees).and_then(|t| t.kernel).map(|t| t.root);
    let loader = match f.and_then(|f| f.loader) {
        Some(crate::about::data::proofs::judge::facts::Loader::Measured { tree, .. }) => {
            Some(tree.root)
        }
        _ => None,
    };
    let k = root_arg(keys, "nonos-data/trust/policy/kernel_attest_root.bin", kernel);
    let l = root_arg(keys, "nonos-data/trust/policy/bootloader_attest_root.bin", loader);
    vec![
        Block::Text("On another computer", ELSEWHERE.into()),
        Block::Command(format!(
            "nonos-proof-verify kernel --root {k} --image EFI/nonos/kernel.bin EFI/nonos/kernel.bin"
        )),
        Block::Command(format!(
            "nonos-proof-verify bootloader --root {l} --image EFI/Boot/BOOTX64.EFI EFI/nonos/bootloader.trailer"
        )),
        Block::Text("Export", EXPORT.into()),
    ]
}

pub fn live_page(live: &Live, f: Option<&Facts>, keys: Keys) -> Page {
    let page = |state, word, reason: String, blocks| Page {
        title: TITLE.into(),
        state,
        word,
        reason,
        blocks,
    };
    match live {
        Live::Idle => {
            page(State::Unread, "Not run", "Nothing was checked yet.".into(), elsewhere(f, keys))
        }
        Live::Missing(m) => {
            let (why, mut blocks) = match m {
                Missing::Authority => (
                    String::from("This window cannot read the proof bytes of this boot."),
                    vec![
                        Block::Text("What is missing", AUTHORITY.into()),
                        Block::Text("The smallest safe way", SMALLEST.into()),
                    ],
                ),
                Missing::Served(s, code) => (
                    format!(
                        "The kernel did not serve the {} image (code {code}).",
                        slot_word(*s).to_lowercase()
                    ),
                    Vec::new(),
                ),
                Missing::NoTrailer(s) => (
                    format!(
                        "No trailer could be cut from the {} image.",
                        slot_word(*s).to_lowercase()
                    ),
                    Vec::new(),
                ),
                Missing::NoRoot(s) => (
                    format!("No {} root is known to check against.", slot_word(*s).to_lowercase()),
                    Vec::new(),
                ),
            };
            blocks.extend(elsewhere(f, keys));
            page(State::NotChecked, "Not checked here", why, blocks)
        }
        Live::Ran(runs, changed) => {
            let good = as_it_must(runs, *changed);
            let (state, word, why) = match (changed, good) {
                (false, true) => (State::Proven, "Verified", "Every proof of this boot verified in this window, by the gates' own check."),
                (false, false) => (State::Failed, "Refused", "A proof of this boot did not verify in this window."),
                (true, true) => (State::Proven, "Refused, as it must be", "With one byte of each proof changed, the STARK verifier refused every copy."),
                (true, false) => (State::Failed, "Accepted a changed copy", "A copy with one byte changed was not refused by the STARK verifier: do not trust this check."),
            };
            let why = if runs.is_empty() { "Nothing could be run." } else { why };
            let state = if runs.is_empty() { State::Unread } else { state };
            let mut blocks: Vec<Block> = runs.iter().flat_map(ran_blocks).collect();
            blocks.extend(elsewhere(f, keys));
            page(state, if runs.is_empty() { "Not run" } else { word }, why.into(), blocks)
        }
    }
}
