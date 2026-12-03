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

use super::wake_protocol::{find_stranding, max_passes, schedules, Variant};

#[test]
fn the_kernel_receive_never_sleeps_on_queued_mail_one_sender() {
    assert_eq!(find_stranding(Variant::Kernel, 1), None);
}

#[test]
fn the_kernel_receive_never_sleeps_on_queued_mail_two_senders() {
    assert_eq!(find_stranding(Variant::Kernel, 2), None);
}

/// The search is only evidence if it would have seen the race. Dropping the
/// token from the sleep is the bug the token was added to close.
#[test]
fn without_the_token_check_a_receiver_is_stranded() {
    let trace = find_stranding(Variant::NoTokenCheck, 1).expect("the race must be found");
    // Receiver reads, finds nothing; the sender enqueues, bumps and finds a
    // Running target; only then does the receiver go to sleep.
    assert!(trace.contains(&1) && trace.last() == Some(&0));
}

/// Reading the token after the inbox check reopens the same gap.
#[test]
fn reading_the_token_after_the_check_strands_a_receiver() {
    assert!(find_stranding(Variant::TokenAfterCheck, 1).is_some());
}

/// The space is walked, not cut short. The counts are pinned: a change to
/// the model that shrinks what the search sees fails here, not silently.
#[test]
fn the_search_covers_every_schedule() {
    assert_eq!(schedules(Variant::Kernel, 1), 15);
    assert_eq!(schedules(Variant::Kernel, 2), 1292);
}

/// The pass bound is slack: each extra pass is caused by a sender, so the
/// receiver makes at most one per sender, below MAX_PASSES (4), and the
/// search and the Kani harness also assert it in every state they reach.
#[test]
fn the_pass_bound_never_cuts_a_schedule_short() {
    assert!(max_passes(Variant::Kernel, 1) <= 1);
    assert!(max_passes(Variant::Kernel, 2) <= 2);
}
