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

//! What a staged load holds across the yields of its stage (ADR 0004, the
//! teardown page), read out of the kernel source: a thread killed at a yield
//! parks and never drops its frame, so nothing there owns heap. The call
//! names the account of the parent by its token, and the take asks for the
//! account at each admit (`take_pause_tests.rs`); the values the checks of
//! step 6 clear, the trust anchor and the arguments, are built again at step
//! 11, past the last yield; the records are in the entry, which teardown
//! frees.

use crate::proofs_8::transport_takeover::text::{between, code};

const CALL: &str = include_str!("../../../../src/syscall/microkernel/capsule_load/staged/call.rs");
const ROUTE: &str =
    include_str!("../../../../src/syscall/microkernel/capsule_load/staged/route.rs");
const OVER: &str =
    include_str!("../../../../src/syscall/microkernel/capsule_load/staged/over_run.rs");

#[test]
fn the_call_and_the_route_own_no_heap_across_a_yield() {
    let call = between(CALL, "pub(super) struct Call {", "}");
    for owned in ["Arc", "Vec", "String", "Box"] {
        assert!(!call.contains(owned), "the call holds a {owned}");
    }
    assert!(code(ROUTE).contains(&code("type Cleared = ();")), "step 6 values kept");
    let take = between(ROUTE, "fn take(", "fn copy(");
    assert!(take.contains(&code("stage::take(call, call.class, call.pages)")), "an account held");
    let route = between(ROUTE, "struct Route<'q> {", "}");
    assert!(
        !route.contains("Arc") && !route.contains("StageAccount"),
        "the route holds the account"
    );
    let asked = between(CALL, "fn account(&self)", "pub(super) fn admit(");
    assert!(asked.contains(&code("(account.token() == self.account).then(|| Arc::clone(account))")));
    let over = between(OVER, "pub(super) struct Over<'r> {", "}");
    assert!(!over.contains("Cleared"), "the cleared values carried across the stage");
}

#[test]
fn step_eleven_clears_again_past_the_last_yield() {
    let refusals = between(ROUTE, "fn refusals(", "fn keep(");
    assert!(refusals.contains(&code("cleared.map(drop).map_err(load_errno)")));
    let spawn = between(OVER, "fn spawn(", "staged_start(");
    let again = "let cleared = staged_refusals(&records, self.req.requested_caps, parent);";
    assert!(spawn.contains(&code(again)), "the values of step 6 not built again");
    let attest = between(OVER, "fn attest_again(", "fn spawn(");
    assert!(!attest.contains("staged_refusals"), "cleared before the parent is attested again");
}
