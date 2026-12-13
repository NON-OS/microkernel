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
//! The token that restores the consent to run what this machine installs.
//! Setup keeps it in its own tree on a boot that keeps answers; a boot that
//! keeps nothing holds it in memory beside the answers, so the installer
//! carries it to the new disk. It is worth nothing on another machine or
//! under another kernel, and cannot be made from the disk it is kept on.

pub const CONSENT_PATH: &[u8] = b"/nonos/consent/local.token";
pub const CONSENT_STAGED_PATH: &[u8] = b"/nonos/setup/consent";
pub const CONSENT_LEN: usize = 32;

/// The token in `raw`, or `None` unless exactly CONSENT_LEN bytes and not all
/// zero: zeros are what a withdrawal writes, and restore nothing.
pub fn consent_token(raw: &[u8]) -> Option<[u8; CONSENT_LEN]> {
    let token = <[u8; CONSENT_LEN]>::try_from(raw).ok()?;
    (token != [0u8; CONSENT_LEN]).then_some(token)
}

/// Whether setup asks again on a boot that kept its answers: a token is on
/// disk and the kernel refused it. A changed machine does that (firmware, the
/// boot media, a new TPM), and so does a token planted by a hand on the disk.
/// Either way a person decides again; the token itself grants nothing here.
pub fn asks_again(raw: &[u8], restored: bool) -> bool {
    consent_token(raw).is_some() && !restored
}
