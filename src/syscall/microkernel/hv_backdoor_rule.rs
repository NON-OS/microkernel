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

//! Who may make a VMware backdoor call: the vmmouse capsule alone, by the
//! pid its spawn recorded. Pio is what the syscall table asks; this narrows
//! it to the one capsule the pointer calls are for, so another holder of
//! Pio gets ERRNO_PERM. Pure, and proven on the host
//! (kernel_proofs::hv_backdoor_rule).

/// Whether `caller` may call: it is `holder`, the pid of the live vmmouse
/// capsule, and there is one (0 is none).
pub(crate) const fn caller_may(caller: u32, holder: u32) -> bool {
    holder != 0 && caller == holder
}
