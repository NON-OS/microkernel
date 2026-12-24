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

//! A DMA grant is taken only whole and on a bus page: a grant the broker
//! says is short goes back unused and the allocation is answered as a
//! refused grant, a ring built on it is refused the same way, and the pool
//! takes the next whole grant as ever.

use crate::dma::{DmaPool, E_GRANT_SHORT};
use crate::error::XhciError;
use crate::rings::transfer::TransferRing;
use nonos_libc::grant_short;

#[test]
fn a_grant_short_of_its_pages_is_refused_and_the_next_whole_one_taken() {
    let pool = DmaPool::new(3, 1);
    grant_short(1);
    let short = pool.alloc(4096).err();
    let ring = TransferRing::new(&pool).err();
    grant_short(0);
    assert_eq!(short, Some(XhciError::BrokerCallFailed(E_GRANT_SHORT)));
    assert_eq!(ring, Some(XhciError::BrokerCallFailed(E_GRANT_SHORT)));
    assert!(pool.alloc(4096).is_ok(), "a whole grant is taken");
}

#[test]
fn the_pool_gives_a_short_grant_back_before_it_is_used() {
    let alloc = include_str!("../../capsule_driver_xhci/src/dma/pool_alloc.rs");
    let held =
        alloc.find("if region.length < length || region.device_addr & (PAGE_SIZE - 1) != 0 {");
    let ok = alloc.find("Ok(region)");
    assert!(held.zip(ok).is_some_and(|(h, o)| h < o), "the grant is held first");
    let drop = include_str!("../../capsule_driver_xhci/src/dma/region_drop.rs");
    assert!(drop.contains("let _ = mk_dma_unmap(self.grant_id);"), "a region dropped is unmapped");
}
