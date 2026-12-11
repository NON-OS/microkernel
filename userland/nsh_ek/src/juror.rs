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

//! The juror half of a TPM challenge
//! (nox/vyper/docs/specification-tpm-challenge.md). A juror drawn for a
//! machine checks that the EK it shows is the one its machine id was
//! derived from and that its certificate leads to a pinned vendor root,
//! makes one credential to that EK for the name of the attestation key the
//! bond holds, and keeps sending it through the answer window, which is
//! the commit window of the jury. It votes not genuine on three things
//! only: a certificate that does not hold, a wrong answer, or no answer by
//! the time the vote must be committed. A send that fails, a timeout or a
//! busy machine is never a vote: the next try is set, its gap doubling
//! from FIRST_GAP to MOST_GAP. Pure: the clock, the randomness, the chain
//! reads and the transport are the caller.

use crate::chain::{check_ek, EkRefusal, Root};
use crate::juror_vote::{Evidence, NotGenuine, Step, Vote};
use crate::make::{make_credential, Credential};
use crate::public::EkPublic;

/// The commit window of NoxJury (jury_state.vy COMMIT_WINDOW), in seconds.
pub const ANSWER_WINDOW: u64 = 172_800;
/// Kept at the end of the window to get the commit of the vote on chain.
pub const COMMIT_MARGIN: u64 = 3_600;
pub const FIRST_GAP: u64 = 60;
pub const MOST_GAP: u64 = 3_600;

/// One check of one machine by one juror.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub credential: Credential,
    secret: [u8; 32],
    closes: u64,
    next: u64,
    gap: u64,
    vote: Option<Vote>,
}

impl Check {
    /// The check for a jury drawn at `drawn`, or the vote the evidence
    /// alone decides. `secret` and `random` are fresh for each check.
    pub fn open(
        e: &Evidence<'_>,
        roots: &[Root],
        secret: &[u8; 32],
        random: &[u8; 64],
        drawn: u64,
    ) -> Result<Check, Vote> {
        let no = |why| Vote::NotGenuine(why);
        let ek = EkPublic::parse(e.ek_area).ok_or(no(NotGenuine::Certificate(EkRefusal::Key)))?;
        if !e.registered {
            return Err(no(NotGenuine::NotTheKey));
        }
        check_ek(e.ek_cert, e.cas, &ek, roots).map_err(|r| no(NotGenuine::Certificate(r)))?;
        let credential = make_credential(&ek, e.ak_name, secret, random)
            .ok_or(no(NotGenuine::Certificate(EkRefusal::Key)))?;
        let closes = drawn + ANSWER_WINDOW - COMMIT_MARGIN;
        Ok(Check { credential, secret: *secret, closes, next: drawn, gap: FIRST_GAP, vote: None })
    }

    /// What to do at `now`. Silence is a vote only once the window closes.
    pub fn step(&self, now: u64) -> Step {
        match self.vote {
            Some(v) => Step::Vote(v),
            None if now >= self.closes => Step::Vote(Vote::NotGenuine(NotGenuine::Silent)),
            None if now >= self.next => Step::Send,
            None => Step::Wait(self.next.min(self.closes)),
        }
    }

    /// A send at `now` got no answer: the next try, never a vote.
    pub fn unanswered(&mut self, now: u64) {
        self.next = now + self.gap;
        self.gap = (self.gap * 2).min(MOST_GAP);
    }

    /// The machine answered at `now` with what ActivateCredential gave it.
    /// An answer after the window closed changes nothing.
    pub fn answered(&mut self, now: u64, answer: &[u8]) {
        if self.vote.is_some() || now >= self.closes {
            return;
        }
        let same = answer.len() == 32
            && answer.iter().zip(&self.secret).fold(0u8, |a, (x, y)| a | (x ^ y)) == 0;
        self.vote =
            Some(if same { Vote::Genuine } else { Vote::NotGenuine(NotGenuine::WrongAnswer) });
    }
}
