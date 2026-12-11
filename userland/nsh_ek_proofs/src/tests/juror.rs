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

//! The juror of a TPM challenge: it votes not genuine on a certificate that
//! does not hold, a wrong answer or silence at the end of the window, and
//! on nothing else; an unreachable machine is tried again through the
//! whole window. That a TPM recovers the credential is shown against a
//! software TPM in tpm_enroll_proofs.

use nsh_ek::{ak_name, Check, Evidence, NotGenuine, Root, Step, Vote};
use nsh_ek::{ANSWER_WINDOW, COMMIT_MARGIN, FIRST_GAP, MOST_GAP};

const EK_CERT: &[u8] = include_bytes!("../../vectors/swtpm-ek-rsa.der");
pub(super) const EK_PUBLIC: &[u8] = include_bytes!("../../vectors/swtpm-ek-rsa.public");
pub(super) const LOCAL_CA: &[u8] = include_bytes!("../../vectors/swtpm-localca.der");
pub(super) const HELD: [Root; 1] = [Root { name: "the local CA", der: LOCAL_CA }];
pub(super) const SECRET: [u8; 32] = [9; 32];
pub(super) const DRAWN: u64 = 1_800_000_000;
const CLOSES: u64 = DRAWN + ANSWER_WINDOW - COMMIT_MARGIN;

pub(super) fn evidence(name: &[u8; 34]) -> Evidence<'_> {
    Evidence { ek_area: EK_PUBLIC, ek_cert: EK_CERT, cas: &[], registered: true, ak_name: name }
}

fn open() -> Check {
    let name = ak_name(&[1; 32], &[2; 32]);
    Check::open(&evidence(&name), &HELD, &SECRET, &[7; 64], DRAWN).expect("the evidence holds")
}

fn no(why: NotGenuine) -> Step {
    Step::Vote(Vote::NotGenuine(why))
}

#[test]
fn a_machine_that_answers_with_the_credential_is_genuine() {
    let mut c = open();
    assert_eq!(c.step(DRAWN), Step::Send, "the first try is at the draw");
    assert_eq!(c.credential.secret.len(), 256, "made to the 2048-bit EK shown");
    c.answered(DRAWN + 5, &SECRET);
    assert_eq!(c.step(DRAWN + 5), Step::Vote(Vote::Genuine));
    c.answered(DRAWN + 6, &[0; 32]);
    assert_eq!(c.step(CLOSES + 1), Step::Vote(Vote::Genuine), "a vote once made stays");
}

#[test]
fn an_unreachable_machine_is_tried_through_the_whole_window_then_silent() {
    let mut c = open();
    let (mut now, mut sends, mut gaps) = (DRAWN, 0u32, Vec::new());
    loop {
        match c.step(now) {
            Step::Send => {
                sends += 1;
                c.unanswered(now);
            }
            Step::Wait(until) => {
                assert!(until > now && until <= CLOSES);
                gaps.push(until - now);
                now = until;
            }
            Step::Vote(v) => {
                assert_eq!(v, Vote::NotGenuine(NotGenuine::Silent));
                break;
            }
        }
    }
    assert_eq!(now, CLOSES, "no vote before the window closes");
    assert_eq!(gaps[..7], [60, 120, 240, 480, 960, 1920, 3600]);
    assert_eq!((gaps[0], *gaps.iter().max().unwrap()), (FIRST_GAP, MOST_GAP));
    assert!(sends >= 48, "{sends} tries in two days");
    assert_eq!(c.step(CLOSES - 1), Step::Wait(CLOSES), "one second early is still no vote");
}

#[test]
fn a_machine_down_for_a_day_and_a_half_still_clears_itself() {
    let mut c = open();
    let mut now = DRAWN;
    while now < DRAWN + 129_600 {
        match c.step(now) {
            Step::Send => c.unanswered(now),
            Step::Wait(until) => now = until,
            Step::Vote(v) => panic!("voted {v:?} at {now}"),
        }
    }
    assert_eq!(c.step(now), Step::Send);
    c.answered(now, &SECRET);
    assert_eq!(c.step(now), Step::Vote(Vote::Genuine));
}

#[test]
fn a_wrong_answer_is_not_genuine_and_a_late_one_changes_nothing() {
    let mut c = open();
    c.answered(DRAWN + 9, &[8; 32]);
    assert_eq!(c.step(DRAWN + 9), no(NotGenuine::WrongAnswer));
    c.answered(DRAWN + 10, &SECRET);
    assert_eq!(c.step(DRAWN + 10), no(NotGenuine::WrongAnswer), "the first answer is the answer");
    let mut short = open();
    short.answered(DRAWN, &SECRET[..31]);
    assert_eq!(short.step(DRAWN), no(NotGenuine::WrongAnswer), "a prefix is not the credential");
    let mut late = open();
    late.answered(CLOSES, &SECRET);
    assert_eq!(late.step(CLOSES), no(NotGenuine::Silent), "after the window closed");
}
