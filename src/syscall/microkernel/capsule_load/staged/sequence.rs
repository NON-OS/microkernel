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
//! The order of a staged load (ADR 0004, checks page, steps 2 to 13): each
//! step a call on `Steps`, the next one made only once the last answered, and
//! `finish` on every return once the entry is taken. Steps 10 to 12 run over
//! the run itself, in `OverRun`. Pure and generic, so `kernel_proofs` runs
//! this very order over a record of each call; the kernel answers in
//! `route.rs` and `over_run.rs`.

/// The steps of the checks page before the run is read, each with its errno.
pub(crate) trait Steps {
    /// What steps 2 and 3 admit: the parent, its class, the name of its
    /// account and the frames; no heap, as it lives across the yields.
    type Call;
    type Ticket;
    type Records;
    /// What step 6 hands on to the start.
    type Cleared;
    /// The digest step 9 took.
    type Staged;
    /// Steps 2 and 3: the parent bound by rule 4, the lengths, the frames
    /// within the class: EPERM, EINVAL, ENOMEM; nothing taken yet.
    fn admit(&mut self) -> Result<Self::Call, i64>;
    /// Step 4: an entry of the books: ENOMEM, or EPERM once the account is gone.
    fn take(&mut self, call: &Self::Call) -> Result<Self::Ticket, i64>;
    /// Step 5: the records, each in one piece with no yield.
    fn copy(&mut self) -> Result<Self::Records, i64>;
    /// Step 6: every refusal that needs no digest.
    fn refusals(&mut self, call: &Self::Call, r: &Self::Records) -> Result<Self::Cleared, i64>;
    /// Step 5, its end: the records into the entry, before the next yield.
    fn keep(&mut self, t: &Self::Ticket, r: Self::Records) -> Result<(), i64>;
    /// Step 7: the rate and the gate: EAGAIN.
    fn pace(&mut self, t: &Self::Ticket) -> Result<(), i64>;
    /// Step 8: the promise and the run: ENOMEM. Its first byte.
    fn claim(&mut self, t: &Self::Ticket) -> Result<u64, i64>;
    /// Step 9: the image into the run, hashed unit by unit: EFAULT.
    fn stage(&mut self, t: &mut Self::Ticket) -> Result<Self::Staged, i64>;
    /// Past the last yield: the records out of the entry again.
    fn back(&mut self, t: &Self::Ticket) -> Result<Self::Records, i64>;
    /// Steps 10 to 12 over the run (`over_run`), the child then imprinted.
    fn start(&mut self, t: &mut Self::Ticket, at: u64, begun: Begun<Self>) -> Result<u32, i64>;
    /// Step 13, on every return once the entry is taken.
    fn finish(&mut self, t: Self::Ticket);
}

/// What the start of steps 10 to 12 is given by the steps before it.
pub(crate) type Begun<S> =
    (<S as Steps>::Call, <S as Steps>::Records, <S as Steps>::Cleared, <S as Steps>::Staged);

/// Steps 10 to 12, over the run the image lies in.
pub(crate) trait OverRun {
    type Parent;
    /// Step 10: the image and its digest, from the run and the digest of step 9.
    fn image(&mut self) -> Result<(), i64>;
    /// Step 11: the parent attested again and its class read again: EPERM.
    fn attest_again(&mut self) -> Result<Self::Parent, i64>;
    /// Step 11, the trust checks on the image of step 10, then step 12, the start.
    fn spawn(&mut self, parent: Self::Parent) -> Result<u32, i64>;
}

/// A staged load: the pid of the child, or the errno of the step that refused.
pub(crate) fn run<S: Steps>(s: &mut S) -> Result<i64, i64> {
    let call = s.admit()?;
    let mut t = s.take(&call)?;
    let started = steps(s, &mut t, call);
    s.finish(t);
    started.map(i64::from)
}

fn steps<S: Steps>(s: &mut S, t: &mut S::Ticket, call: S::Call) -> Result<u32, i64> {
    let records = s.copy()?;
    let cleared = s.refusals(&call, &records)?;
    s.keep(t, records)?;
    s.pace(t)?;
    let at = s.claim(t)?;
    let staged = s.stage(t)?;
    let records = s.back(t)?;
    s.start(t, at, (call, records, cleared, staged))
}

/// Steps 10 to 12 in order: the child, or the errno of the step that refused.
pub(crate) fn over_run<O: OverRun>(o: &mut O) -> Result<u32, i64> {
    o.image()?;
    let parent = o.attest_again()?;
    o.spawn(parent)
}
