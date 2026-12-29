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

//! How long login waits on each service it calls. With no bound, one answer
//! lost or never sent held the login screen where it stood.

/// A call to the compositor or the desktop shell.
pub const CALL_WAIT_MS: u64 = 5_000;

/// A call to the keyring, which may run its key derivation first: the
/// bound the shell gives the same work (keyring_client).
pub const KEYRING_WAIT_MS: u64 = 60_000;
