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

//! Asking the TPM for a signed document, on a worker thread.
//!
//! A TPM takes a good part of a second to sign, and one that hangs takes far
//! longer, so the window thread never waits for it: it starts a worker, goes
//! on painting, and looks on each tick whether the answer is in. The worker
//! makes the calls and nothing else; the checks run where the answer is
//! taken. One question at a time, and the answer lands in a static, so a
//! worker that ends after its window closed writes into memory still there.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use nonos_libc::{mk_attest_doc, Handoff, Look, WorkerSeat};
use nsh_attest::consts::MAX_DOC;

use super::super::check::{check, Taken};
use super::super::judge::signed::Signed;
use super::clock::{clock, uptime};
use super::registry::bytes;
use crate::about::data::attest_challenge::challenge;

/// The kernel signs a few in a row and then one a second (EAGAIN).
const AGAIN: i64 = -11;

/// What the worker brought back.
enum Raw {
    Nothing(Signed),
    Answer(Answer),
}

struct Answer {
    document: Vec<u8>,
    challenge: [u8; 32],
    before: Vec<u8>,
    after: Vec<u8>,
    asked: String,
    at_ms: Option<u64>,
}

static ANSWER: Handoff<Raw> = Handoff::new();
static SEAT: WorkerSeat = WorkerSeat::new();

/// Starts a worker on one question. False when the last one is still out or
/// no thread could be started: then nothing was asked.
pub fn send() -> bool {
    if !ANSWER.claim() {
        return false;
    }
    let started = SEAT.spawn(work, 0).is_ok();
    if !started {
        ANSWER.release();
    }
    started
}

/// The checked answer, once it is in.
pub fn answer() -> Option<Signed> {
    match ANSWER.poll() {
        Look::Ready(Raw::Nothing(s)) => Some(s),
        Look::Ready(Raw::Answer(a)) => Some(check(Taken {
            document: &a.document,
            challenge: &a.challenge,
            before: &a.before,
            after: &a.after,
            asked: a.asked,
            at_ms: a.at_ms,
        })),
        Look::Idle | Look::Waiting => None,
    }
}

fn work(_: usize) {
    ANSWER.put(match ask() {
        Ok(a) => Raw::Answer(a),
        Err(s) => Raw::Nothing(s),
    });
}

fn ask() -> Result<Answer, Signed> {
    let before = bytes().ok_or(Signed::Refused)?;
    let challenge = challenge().ok_or(Signed::NoChallenge)?;
    let (asked, at_ms) = (clock(), uptime());
    let mut document = vec![0u8; MAX_DOC];
    match mk_attest_doc(&challenge, &mut document) {
        AGAIN => return Err(Signed::Paced),
        rc => match usize::try_from(rc) {
            Ok(n) if n <= document.len() => document.truncate(n),
            Ok(_) => return Err(Signed::Malformed),
            Err(_) => return Err(Signed::Refused),
        },
    }
    let after = bytes().unwrap_or_default();
    Ok(Answer { document, challenge, before, after, asked, at_ms })
}
