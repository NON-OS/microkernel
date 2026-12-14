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

//! The rules of the local-build tier: who may start a program this machine built,
//! with what, and which files it may reach (src/security/local_build/rules.rs).

#[path = "../../../../../src/security/local_build/admitted.rs"]
pub mod admitted;
#[path = "../../../../../src/security/local_build/publish_rule.rs"]
pub mod publish_rule;
#[path = "../../../../../src/security/local_build/rules.rs"]
pub mod rules;

#[cfg(test)]
mod admit_tests;
#[cfg(test)]
mod admitted_tests;
#[cfg(test)]
mod ceiling_tests;
#[cfg(test)]
mod path_tests;
#[cfg(test)]
mod publish_tests;
#[cfg(test)]
mod release_form_tests;
#[cfg(test)]
mod release_tests;
#[cfg(test)]
mod root_tests;
