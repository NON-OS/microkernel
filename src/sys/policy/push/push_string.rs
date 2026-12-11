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

//! `push_string`: applies the host name or domain name field after
//! validation, rejecting other fields as the wrong type.

use crate::sys::policy::field_id::PolicyField;
use crate::sys::policy::hostname;

use super::error::PolicyPushError;

pub fn push_string(field: PolicyField, value: &str) -> Result<(), PolicyPushError> {
    match field {
        PolicyField::Hostname => hostname::set(value).map_err(|_| PolicyPushError::InvalidValue),
        PolicyField::DomainName => {
            hostname::set_domain(value).map_err(|_| PolicyPushError::InvalidValue)
        }
        _ => Err(PolicyPushError::WrongType),
    }
}
