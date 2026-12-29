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
//! What the review screen does with the consent to run what the machine
//! installs. Install holds the token for the installer, a consent given on
//! an earlier boot as well, so the installed disk runs what setup said it
//! would. Amnesic grants for this boot alone and writes nothing. A boot
//! that kept its answers, and a token the kernel refuses, asks again.

use nonos_policy_proto::setup_record::asks_again;
use setup_screen_proofs::consent::again::decide;
use setup_screen_proofs::consent::apply::{act, Act};
use setup_screen_proofs::consent::mark::{clear, marked, why, Why};
use setup_screen_proofs::server::step::Outcome;

#[test]
fn install_holds_the_token_for_the_installer() {
    assert_eq!(act(true, false, true), Act::Carry);
    assert_eq!(act(true, true, true), Act::Carry, "given on an earlier boot");
}

#[test]
fn amnesic_grants_for_this_boot_alone() {
    assert_eq!(act(true, false, false), Act::ThisBoot);
    assert_eq!(act(true, true, false), Act::Nothing, "restored already");
}

#[test]
fn a_withdrawal_is_kept_whatever_the_mode() {
    assert_eq!(act(false, true, true), Act::Withdraw);
    assert_eq!(act(false, true, false), Act::Withdraw);
}

#[test]
fn no_consent_given_does_nothing() {
    assert_eq!(act(false, false, true), Act::Nothing);
    assert_eq!(act(false, false, false), Act::Nothing);
}

#[test]
fn a_refused_token_asks_again_and_nothing_else_does() {
    let token = [7u8; 32];
    assert!(asks_again(&token, false), "kept, and refused here");
    assert!(!asks_again(&token, true), "restored: nothing to ask");
    assert!(!asks_again(&[0u8; 32], false), "a withdrawal asks nothing");
    assert!(!asks_again(&token[..31], false), "not a token");
}

#[test]
fn only_enter_on_also_grants_again() {
    assert_eq!(decide(&Outcome::Advance, 1), Some(true));
    assert_eq!(decide(&Outcome::Advance, 0), Some(false), "the row it opens on");
    assert_eq!(decide(&Outcome::Back, 1), Some(false), "Esc grants nothing");
    assert_eq!(decide(&Outcome::Stay, 1), None, "arrows keep the screen");
}

#[test]
fn a_refused_consent_asks_first_and_a_mark_asks_only_where_nothing_runs() {
    for (allowed, marked) in [(false, false), (false, true), (true, false), (true, true)] {
        assert_eq!(why(true, allowed, marked), Some(Why::Refused), "{allowed} {marked}");
    }
    assert_eq!(why(false, false, true), Some(Why::Marked), "asked for in Settings");
    assert_eq!(why(false, true, true), None, "installed software runs already");
    assert_eq!(why(false, false, false), None, "nothing asked for");
    assert_eq!(why(false, true, false), None);
}

#[test]
fn with_no_store_answering_no_mark_is_read_and_none_is_said_cleared() {
    assert!(!marked(), "a store that does not answer asks nothing");
    assert!(!clear(), "nor says a clear was kept");
}
