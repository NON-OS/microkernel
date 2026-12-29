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

//! What the person is told after asking for something of a listing.

/// What the user is told after asking.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    Queued,
    Opening,
    Busy,
    /// Refused outright, with the kernel errno (`refused`).
    Refused(i64),
    NotInstallable,
    /// A NONOS capsule or community listing: part of the image of this system,
    /// so there is nothing to install and the dock starts it.
    InImage,
    /// A Linux listing the market says this machine cannot install yet.
    NotReady,
    /// A listing whose name the window did not show whole.
    Unseen,
    /// The last install stopped for a reason no retry changes.
    Cannot,
    /// An uninstall was queued.
    Removing,
    /// Only something installed can be uninstalled.
    NotInstalled,
    /// An install or uninstall of it is still moving.
    Moving,
    /// A package not installed has nothing to start.
    InstallFirst,
    /// The install of a tier was queued, its model to come over a direct
    /// connection, as the person asked with `d`.
    QueuedDirect,
    /// `d` on a listing with no direct download to offer.
    NoDirect,
    /// A the names of sold listing went to the wallet (op 19/0, the plan).
    InWallet,
    /// Another purchase still waits in the wallet (EBUSY).
    WalletWaiting,
    /// The meter, which carries the names, did not take them.
    NoMeter,
    /// The meter was busy and did not answer in time: it may have taken the
    /// names after the store stopped waiting.
    MeterLate,
    /// The order state and plain byte, from ORDER_STATUS (v1.4.42).
    Order(u8, bool),
    /// An app built here: the Terminal was asked to start it.
    Starting,
    /// No Terminal holds its service, so none was asked.
    NoTerminal,
    /// The Terminal answered, with a nonos_terminal_start status.
    Terminal(i32),
    /// The Terminal was asked and did not answer in time.
    TerminalSilent,
    /// An app from another machine whose files the Terminal refused; the
    /// sentence of the check is `State::refusal`.
    Checked,
    /// The enrol of an app from another machine (release_start.rs).
    Enrol(super::release_start::EnrolSaid),
    /// The shell was asked to raise the prompt that trusts a developer key.
    Trust(super::trust_said::Trust),
    /// The shell was asked to raise the prompt that stops trusting a key.
    Untrust(super::trust_said::Trust),
    /// `t` on a listing with no developer key trusted here.
    NoTrustedKey,
    /// The shell was asked to raise the prompt that posts a review.
    Review(super::review_said::Post),
}
