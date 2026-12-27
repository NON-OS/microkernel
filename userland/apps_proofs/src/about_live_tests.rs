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

//! Check it yourself, on the Proofs screen: on a kernel that serves this
//! window no proof bytes it says what is missing and how it could be closed,
//! and shows no pass; given the bytes of a real enrolment it verifies them
//! with the gates' own check and refuses a copy with one byte changed.

use nonos_boot_check::image::measure;
use nonos_boot_check::{BootError, Slot, Statement};

use crate::about::data::proofs::judge::state::State as Line;
use crate::about::data::proofs::live::{as_it_must, Inputs, Live, Missing, Ran};
use crate::about::data::proofs::will_serve;
use crate::about::state::State;
use crate::about::view::{Block, Page, View};
use crate::about_nav_tests::window;

const LOADER: &[u8] = include_bytes!("../../../nonos-boot-measure/src/tests/fixture/loader.efi");
const TRAILER: &[u8] = include_bytes!("../../../nonos-boot-measure/src/tests/fixture/trailer.bin");
const ROOT: &[u8; 32] = include_bytes!("../../../nonos-boot-measure/src/tests/fixture/root.bin");

fn loader(measurement: Option<[u8; 32]>) -> Inputs {
    let measurement = measurement.unwrap_or_else(|| measure(Slot::Loader, LOADER).unwrap());
    Inputs { slot: Slot::Loader, root: *ROOT, measurement, trailer: TRAILER.to_vec() }
}

fn opened() -> State {
    let mut s = window();
    s.proofs.refresh();
    s
}

fn page(s: &State) -> Page {
    s.proofs.page().expect("the page of Check it yourself")
}

fn text(p: &Page) -> String {
    let b = p.blocks.iter().map(|b| match b {
        Block::Text(l, t) | Block::Value(l, t) => format!("{l}: {t}"),
        Block::Command(c) => format!("$ {c}"),
    });
    [p.word.to_string(), p.reason.clone()].into_iter().chain(b).collect::<Vec<_>>().join("\n")
}

fn value<'a>(p: &'a Page, label: &str) -> &'a str {
    p.blocks
        .iter()
        .find_map(|b| match b {
            Block::Value(l, t) if *l == label => Some(t.as_str()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no {label} in\n{}", text(p)))
}

const NONE: Missing = Missing::Served(Slot::Kernel, -2);

#[test]
fn without_the_bytes_it_says_what_is_missing_and_shows_no_pass() {
    will_serve(Err(NONE));
    let mut s = opened();
    s.proofs.check_yourself();
    assert_eq!(s.proofs.view, View::Live);
    let p = page(&s);
    assert_eq!((p.state, p.word), (Line::NotChecked, "Not checked here"));
    let all = text(&p);
    for said in [
        "did not serve the kernel trailer (code -2)",
        "nothing was verified here",
        "--image EFI/nonos/kernel.bin EFI/nonos/kernel.bin",
        "nonos-data/trust/policy/kernel_attest_root.bin",
        "EFI/nonos/bootloader.trailer",
        "attest export FILE",
    ] {
        assert!(all.contains(said), "{said} not in\n{all}");
    }
    s.proofs.change_byte();
    assert_eq!(page(&s).state, Line::NotChecked, "nothing to change without the bytes");
}

#[test]
fn every_other_missing_piece_is_named_and_never_a_pass() {
    for m in [Missing::Served(Slot::Loader, -34), Missing::NoRoot(Slot::Kernel)] {
        will_serve(Err(m));
        let mut s = opened();
        s.proofs.check_yourself();
        let p = page(&s);
        assert_eq!(p.state, Line::NotChecked, "{m:?}");
        assert!(text(&p).contains("nothing was verified here"), "{m:?}");
    }
}

#[test]
fn a_real_enrolment_verifies_and_one_changed_byte_is_refused() {
    will_serve(Ok(vec![loader(None)]));
    let mut s = opened();
    s.proofs.check_yourself();
    let p = page(&s);
    assert_eq!((p.state, p.word), (Line::Proven, "Verified"), "{}", text(&p));
    assert!(value(&p, "Loader").starts_with("verified, "));
    assert!(value(&p, "Loader").ends_with(" ms on this machine"));
    assert_eq!(
        value(&p, "Loader proof"),
        format!("format 7, {} bytes", TRAILER.len() - 13 - 266 - 4)
    );
    assert_eq!(value(&p, "Loader words").split(' ').count(), 9);
    assert!(value(&p, "Loader statement").contains(" at epoch 1"));
    assert!(text(&p).contains("caught only from another computer"), "{}", text(&p));

    s.proofs.change_byte();
    let p = page(&s);
    assert_eq!((p.state, p.word), (Line::Proven, "Refused, as it must be"), "{}", text(&p));
    assert!(value(&p, "Loader").starts_with("refused by the STARK verifier"));
    assert!(value(&p, "Byte changed").contains("inside the proof"));
}

#[test]
fn a_proof_that_does_not_hold_is_refused_in_red() {
    will_serve(Ok(vec![loader(Some([9; 32]))]));
    let mut s = opened();
    s.proofs.check_yourself();
    let p = page(&s);
    assert_eq!((p.state, p.word), (Line::Failed, "Refused"));
    assert!(value(&p, "Loader").starts_with("refused before the proof: Path"));
}

#[test]
fn a_changed_copy_that_holds_is_never_shown_as_good() {
    let statement = Statement::new(Slot::Loader, *ROOT, [1; 32]).unwrap();
    let held = |held| Ran {
        statement,
        held,
        ms: Some(3),
        proof_bytes: 1,
        format: Some(8),
        changed_at: Some(0),
    };
    let mut s = opened();
    s.proofs.check_yourself();
    s.proofs.live = Live::Ran(vec![held(Ok(()))], true);
    let p = page(&s);
    assert_eq!((p.state, p.word), (Line::Failed, "Accepted a changed copy"));
    s.proofs.live = Live::Ran(vec![held(Err(BootError::Path))], true);
    assert_eq!(page(&s).state, Line::Failed, "refused, but not by the proof");
    s.proofs.live = Live::Ran(Vec::new(), false);
    assert_eq!((page(&s).state, page(&s).word), (Line::Unread, "Not run"));
    s.proofs.live = Live::Ran(Vec::new(), true);
    assert_eq!(page(&s).state, Line::Unread);
    assert!(!as_it_must(&[], false) && !as_it_must(&[], true), "nothing run is no pass");
}

#[test]
fn back_from_the_check_is_the_board() {
    will_serve(Err(NONE));
    let mut s = opened();
    s.proofs.check_yourself();
    assert!(s.proofs.back());
    assert_eq!(s.proofs.view, View::Board);
}
