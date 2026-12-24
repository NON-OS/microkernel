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
mod barrier;
mod page;
mod pool;
mod pool_alloc;
mod region;
mod region_access;
mod region_as_mut_ptr;
mod region_copy;
mod region_drop;
mod region_phys;
mod region_user_va;
mod region_zero;
pub use barrier::{doorbell_barrier, read_barrier};
pub use pool::DmaPool;
// Reached by the host proofs (userland/xhci_proofs), not by the capsule.
#[allow(unused_imports)]
pub use pool_alloc::{below_4g, E_GRANT_SHORT};
pub use region::DmaRegion;
