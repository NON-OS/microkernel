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

//! Where a path under `/toolchains` points, parsed once at the edge of the
//! mount: the top, or a bundle by its name and a path inside it. A path no
//! bundle can hold is refused here, before any lookup.

use nonos_toolchain_bundle::Name;

use crate::store::toolchains::TOOLCHAINS;
use crate::store::StoreError;

/// The longest bundle name, as the format allows it.
const NAME_MAX: usize = 32;
/// The path field of an entry.
const PATH_MAX: usize = 256;
/// The longest component a listing can carry.
const COMPONENT_MAX: usize = 255;

pub(super) enum Spot<'a> {
    /// `/toolchains` itself.
    Top,
    /// A bundle, and a path inside it; empty for its root.
    In(Name, &'a str),
}

/// The spot `path` names. EINVAL for a control byte or an empty, `.` or
/// `..` component; ENAMETOOLONG past a field; ENOENT for a name or path
/// that breaks the rule of the format, so no bundle holds it.
pub(super) fn spot(path: &str) -> Result<Spot<'_>, StoreError> {
    if path.bytes().any(|b| b < 0x20 || b == 0x7f) {
        return Err(StoreError::Inval);
    }
    let rest = path.strip_prefix(TOOLCHAINS).ok_or(StoreError::Inval)?;
    if rest.is_empty() {
        return Ok(Spot::Top);
    }
    let rest = rest.strip_prefix('/').ok_or(StoreError::NotFound)?;
    match rest.split_once('/') {
        None => Ok(Spot::In(bundle_name(rest)?, "")),
        Some((name, below)) => {
            let name = bundle_name(name)?;
            Ok(Spot::In(name, entry_path(below)?))
        }
    }
}

fn component(text: &str) -> Result<(), StoreError> {
    match text {
        "" | "." | ".." => Err(StoreError::Inval),
        long if long.len() > COMPONENT_MAX => Err(StoreError::NameTooLong),
        _ => Ok(()),
    }
}

fn bundle_name(text: &str) -> Result<Name, StoreError> {
    component(text)?;
    if text.len() > NAME_MAX {
        return Err(StoreError::NameTooLong);
    }
    Name::parse(text).map_err(|_| StoreError::NotFound)
}

fn entry_path(text: &str) -> Result<&str, StoreError> {
    text.split('/').try_for_each(component)?;
    if text.len() > PATH_MAX {
        return Err(StoreError::NameTooLong);
    }
    if !text.is_ascii() {
        return Err(StoreError::NotFound);
    }
    Ok(text)
}
