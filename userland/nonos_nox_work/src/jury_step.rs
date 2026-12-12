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

//! The next thing a machine sends for one jury panel, from what NoxJury
//! says of it (jury_view.rs), whether it is first in the draw queue, the
//! machine id and the chain head: its block number and timestamp. A call
//! sent at that head lands at block head + 1, a second later at the
//! earliest; a commit or reveal keeps TIME_MARGIN seconds clear of the end
//! of its window, so it does not land after it. Every step but commit and
//! reveal is open to anyone, so a panel moves as long as one machine runs.
//! Pure: the views and the head come from the caller.

use alloc::vec::Vec;

use nonos_marketplace_abi::Keccak;

use crate::jury_calls as c;
use crate::jury_plan::{draw_seed, Seed};
use crate::jury_view::{Decision, Panel, APPEALABLE, DRAWN, OPEN, RESOLVED};

/// Seconds kept clear of the end of the commit and reveal windows.
pub const TIME_MARGIN: u64 = 600;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// draw(juryId), with the header the seed names (jury_plan.rs).
    Draw(Seed),
    /// commitVote for the seat at this index.
    Commit(usize),
    /// revealVote for the seat at this index.
    Reveal(usize),
    Resolve,
    Finalize,
    /// Nothing to send before the chain reaches this block.
    WaitBlock(u64),
    /// Nothing to send before the chain reaches this timestamp.
    WaitTime(u64),
    /// Another panel is first in the draw queue.
    Behind,
    /// Nothing more to send for this panel.
    Done,
}

/// The next step of `machine` on a panel, at the chain `head` and `time`.
pub fn step(
    p: &Panel,
    d: &Decision,
    first: bool,
    machine: &[u8; 32],
    head: u64,
    time: u64,
) -> Step {
    let at = time.saturating_add(1);
    match p.state {
        OPEN if !first => Step::Behind,
        OPEN => match draw_seed(p.draw_block, head) {
            Seed::Wait(block) => Step::WaitBlock(block),
            seed => Step::Draw(seed),
        },
        DRAWN => drawn(p, machine, at),
        RESOLVED if d.state == APPEALABLE && at >= d.appeal_end => Step::Finalize,
        RESOLVED if d.state == APPEALABLE => Step::WaitTime(d.appeal_end),
        _ => Step::Done,
    }
}

fn drawn(p: &Panel, machine: &[u8; 32], at: u64) -> Step {
    let revealed = p.revealed.count_ones();
    let seat = p.jurors.iter().position(|j| j == machine);
    if let Some(i) = seat {
        let committed = p.commits[i] != [0; 32];
        let open = p.revealed & (1 << i) == 0;
        if !committed && at.saturating_add(TIME_MARGIN) < p.commit_end {
            return Step::Commit(i);
        }
        if committed && open && at.saturating_add(TIME_MARGIN) < p.reveal_end {
            if at < p.commit_end {
                return Step::WaitTime(p.commit_end);
            }
            return Step::Reveal(i);
        }
    }
    if at >= p.reveal_end || revealed == 5 {
        return Step::Resolve;
    }
    Step::WaitTime(p.reveal_end)
}

/// The calldata of `step` on panel `jury` for `machine`: a proved draw
/// needs the header, a commit or reveal the vote and its salt; a wait
/// sends nothing.
pub fn step_call(
    k: &impl Keccak,
    step: Step,
    jury: &[u8; 32],
    machine: &[u8; 32],
    header: Option<&[u8]>,
    vote: Option<(u128, [u8; 32])>,
) -> Option<Vec<u8>> {
    match step {
        Step::Draw(Seed::Header(_)) => Some(c::draw(jury, Some(header?))),
        Step::Draw(_) => Some(c::draw(jury, None)),
        Step::Commit(_) => {
            let (v, salt) = vote?;
            Some(c::commit_vote(jury, machine, &c::vote_commit(k, jury, machine, v, &salt)))
        }
        Step::Reveal(_) => vote.map(|(v, salt)| c::reveal_vote(jury, machine, v, &salt)),
        Step::Resolve => Some(c::resolve(jury)),
        Step::Finalize => Some(c::finalize(jury)),
        _ => None,
    }
}
