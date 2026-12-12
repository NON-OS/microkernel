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
//! The consent to run what a machine installs, given in setup on the boot
//! What the review screen does with the consent to run what the machine
//! installs. Install holds the token for the installer, a consent given on
//! an earlier boot as well, so the installed disk runs what setup said it
//! would. Amnesic grants for this boot alone and writes nothing.

use setup_screen_proofs::consent::apply::{act, Act};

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
