// NONOS Operating System (AGPL-3.0-or-later)
//! A machine where one invalidation reaches every CPU: the targets drop
//! nothing, and no old translation is left once the round returns.

use super::*;
use crate::model::Reach;

#[test]
fn targets_that_only_answer_leave_no_stale_entry() {
    for n in CPUS {
        for online in 0..n {
            for flush in [Flush::Page, Flush::Full] {
                holds(&Config { reach: Reach::Every, ..round(n, online, flush) });
            }
        }
    }
}

#[test]
fn mutant_targets_only_answer_an_invalidation_of_one_cpu() {
    for n in CPUS {
        let cfg = Config { reach: Reach::OwnUntold, ..round(n, n - 1, Flush::Page) };
        assert_eq!(broken(&cfg), STALE);
    }
}
