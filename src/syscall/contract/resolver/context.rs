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

//! `ResolveContext`: what the resolver checks a token against (current
//! ASID, boot session nonce, revocation epoch, launcher test, allowlist).

pub(in crate::syscall::contract) struct ResolveContext {
    pub(in crate::syscall::contract) current_asid: u32,
    pub(in crate::syscall::contract) boot_session_nonce: Option<[u8; 16]>,
    pub(in crate::syscall::contract) capsule_revocation_epoch: u64,
    /// Whether the caller may ask for a launch its caps do not give: the
    /// desktop shell the kernel spawned, or a capsule SERVES pairs with one.
    pub(in crate::syscall::contract) caller_launches: fn() -> bool,
    /// The syscalls the token permits, derived when the token was installed.
    pub(in crate::syscall::contract) allowlist: crate::syscall::contract::allowlist::Allowlist,
}
