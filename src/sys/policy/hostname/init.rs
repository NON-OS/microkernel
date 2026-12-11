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

//! Host name `init`: stores the default host name and clears the domain
//! name.

use super::state::STATE;

const DEFAULT_HOSTNAME: &[u8] = b"nonos";

pub fn init() {
    let mut state = STATE.lock();
    let len = DEFAULT_HOSTNAME.len();
    state.hostname[..len].copy_from_slice(DEFAULT_HOSTNAME);
    state.hostname_len = len;
    state.domainname_len = 0;
}
