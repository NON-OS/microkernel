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

//! `get_domain`: the current domain name as a string, empty when unset.

extern crate alloc;

use alloc::string::String;

use super::state::STATE;

pub fn get_domain() -> String {
    let state = STATE.lock();
    if state.domainname_len == 0 {
        return String::new();
    }
    String::from_utf8_lossy(&state.domainname[..state.domainname_len]).into_owned()
}
