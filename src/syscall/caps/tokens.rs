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

//! Process capability tokens: `current_caps` and
//! `current_caps_or_default` read the current process token.

use crate::capabilities::CapabilityToken;

pub fn current_caps() -> Option<CapabilityToken> {
    let proc = crate::process::current_process()?;
    Some(proc.capability_token())
}

pub fn current_caps_or_default() -> CapabilityToken {
    current_caps().unwrap_or_else(|| CapabilityToken::empty())
}
