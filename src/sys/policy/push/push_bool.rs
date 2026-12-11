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

//! `push_bool`: applies a boolean policy field, kernel preemption or the
//! keep-across-boots switch, rejecting other fields as the wrong type.

use crate::sys::policy::field_id::PolicyField;
use crate::sys::policy::kernel_preempt::set_kernel_preempt;

use super::error::PolicyPushError;

pub fn push_bool(field: PolicyField, value: bool) -> Result<(), PolicyPushError> {
    match field {
        PolicyField::KernelPreempt => {
            set_kernel_preempt(value);
            Ok(())
        }
        PolicyField::KeepAcrossBoots if crate::security::zerostate::arm_keep(value) => Ok(()),
        PolicyField::KeepAcrossBoots => Err(PolicyPushError::InvalidValue),
        _ => Err(PolicyPushError::WrongType),
    }
}
