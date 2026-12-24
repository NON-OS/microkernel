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

//! The whole x86_64 direct map fits one bitmap span, so all RAM it reaches is
//! managed: held at build time.

use crate::memory::phys::constants::{MAX_MANAGED_SPAN, MAX_PHYSICAL_MEMORY};

const _: () = assert!(MAX_PHYSICAL_MEMORY <= MAX_MANAGED_SPAN);
