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

//! `glob_match`: matches a namespace against a glob, where a trailing `.*`
//! accepts the prefix itself or any dotted child, otherwise exact equality.

pub(super) fn glob_match(glob: &str, candidate: &str) -> bool {
    if let Some(prefix) = glob.strip_suffix(".*") {
        candidate == prefix
            || (candidate.starts_with(prefix)
                && candidate.as_bytes().get(prefix.len()) == Some(&b'.'))
    } else {
        glob == candidate
    }
}
