// NONOS Operating System (AGPL-3.0-or-later)
//! What a plan leaves open, a bit an issue, over every plan there is.

use crate::cases::every;
use crate::spectre::decide::decide;
use crate::spectre::open::open;
use crate::spectre::plan::{Bhb, Meltdown, Ssbd, V2};

#[test]
fn a_bit_is_set_for_each_issue_nothing_is_done_about_and_no_other() {
    let mut seen = 0;
    every(|ids, fw| {
        let plan = decide(ids, fw);
        let left = open(&plan, false);
        let issues = [
            plan.v2 == V2::Vulnerable,
            plan.bhb == Bhb::Vulnerable,
            plan.ssbd == Ssbd::Vulnerable,
            plan.meltdown == Meltdown::Unknown,
            plan.meltdown == Meltdown::Exposed,
        ];
        for (bit, issue) in issues.into_iter().enumerate() {
            assert_eq!(left >> bit & 1 == 1, issue);
        }
        // The trampoline answers the last alone.
        assert_eq!(open(&plan, true), left & 0b1111);
        seen |= left;
    });
    assert_eq!(seen, 0b11111, "an issue no case leaves open is not tested");
}
