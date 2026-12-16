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

//! Calls a workbench member may never make (member_tests holds the list it
//! may).

use super::member::member_may_call;
use crate::syscall::numbers::SyscallNumber as N;

#[test]
fn a_member_signs_nothing_installs_nothing_and_draws_nothing() {
    for n in [
        N::MkLocalSign,
        N::MkLocalConsent,
        N::MkAppInstall,
        N::MkEnroll,
        N::MkDevRootLocal,
        N::MkDeviceSecret,
        N::MkUserObjRead,
        N::MkServiceRegister,
        N::MkSurfaceShare,
        N::MkPeerPin,
        N::MkLinuxRunNet,
        N::MkCapGrant,
    ] {
        assert!(!member_may_call(n), "{n:?}");
    }
}
