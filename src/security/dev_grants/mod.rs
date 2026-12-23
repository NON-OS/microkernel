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

//! Capabilities a person grants an app built on this machine, one at a time
//! and only at the console (`nonos dev grant`, A4.3). An app may be granted
//! a capability only when its local tag binds it among those it may ask for,
//! and the grant is made only when the person types back the code the kernel
//! wrote to the console, which no capsule can read: a grant asked for in a
//! window a capsule draws never completes.

use crate::security::consent_throttle;

mod answer_rule;
mod consent;
mod grant_rule;
mod pending;
mod table;

pub(crate) use answer_rule::from_terminal;
pub use consent::{confirm, request, GrantError};
pub use table::{granted, granted_digest};
