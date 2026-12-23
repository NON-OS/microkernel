// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! What the platform offers (SecurityContext) and the floor of the build
//! (SecurityPolicy), the files of the loader itself.

#[path = "../../../nonos-bootloader/src/security/types/context.rs"]
mod context;

#[path = "../../../nonos-bootloader/src/security/enforce/policy/types.rs"]
mod policy;

pub use context::SecurityContext;
pub use policy::SecurityPolicy;
