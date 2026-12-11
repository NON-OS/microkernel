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

//! Local signing, seals, installing apps and prove jobs.

use crate::capabilities::CapabilityToken;
use crate::syscall::numbers::SyscallNumber;

/// `launcher` says whether the caller is the desktop shell the kernel
/// spawned, or a capsule SERVES pairs with a listing.
pub(super) fn check(
    caps: &CapabilityToken,
    number: SyscallNumber,
    launcher: bool,
) -> Option<bool> {
    Some(match number {
        /*
         * Minting a trailer is a trust operation, so it sits with the
         * enrolment calls rather than with the installer ones.
         */
        SyscallNumber::MkLocalSign => caps.can_local_sign(),

        /* Asking is not minting. */
        SyscallNumber::MkLocalVerify => caps.can_foreign_exec(),

        /*
         * The seal of a family is its supervisor to note in. Reading one hands out
         * the private witness, so it is nonos.prove alone; the handler also
         * asks for Vendor authority.
         */
        SyscallNumber::MkSealNote => caps.can_foreign_exec(),
        SyscallNumber::MkSealRead => caps.can_device_secret(),
        /* A receipt peek and its one drop, by the same gate (seal/sys_keep.rs). */
        SyscallNumber::MkSealPeek | SyscallNumber::MkSealDrop => caps.can_device_secret(),

        /* The right to ask, which is not the right to host. */
        SyscallNumber::MkAppInstall | SyscallNumber::MkAppUninstall => caps.can_app_install(),
        /*
         * The install role, which alone holds LocalSign, leaves its failed
         * job line here; the handler lets it do nothing else.
         */
        SyscallNumber::MkAppInstallStatus => caps.can_app_install_status(),
        /*
         * A launch queues a run of a package already installed, whose program
         * the exec gate holds to its trailer and its box; it installs nothing.
         * So the desktop shell may ask for one too, known by the endpoint the
         * kernel registered for it at spawn, never by a name it chose; and a
         * capsule SERVES lists, so known, for its own listing alone, which
         * the handler holds it to (app_launch_rule.rs).
         */
        SyscallNumber::MkAppLaunch => caps.can_app_install() || (caps.is_valid() && launcher),
        /* Who may ask is the handler to say, by kind. */
        SyscallNumber::MkProveJob => caps.can_ipc(),

        /*
         * The consent is the code the kernel writes to the console, which no
         * capsule can read: asking grants nothing, and confirming needs the
         * code. A valid token is the whole requirement (dev_grants/consent.rs).
         */
        SyscallNumber::MkDevGrant => caps.is_valid(),
        _ => return None,
    })
}
