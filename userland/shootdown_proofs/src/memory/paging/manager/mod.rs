// NONOS Operating System (AGPL-3.0-or-later)
pub mod core;
pub mod mapping;
#[path = "../../../../../../src/memory/paging/manager/pending_flush.rs"]
mod pending_flush;
#[path = "../../../../../../src/memory/paging/manager/pending_flush_install.rs"]
mod pending_flush_install;
pub mod shootdown;
#[path = "../../../../../../src/memory/paging/manager/tlb_scope.rs"]
mod tlb_scope;

use self::core::PagingManager;
use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::error::PagingResult;

/// Map `va`, in the running space or in `asid`, as the api does: the
/// change first, then what it owes. `held` runs in between, where the api
/// lets the manager lock go.
pub fn map(asid: Option<u32>, va: VirtAddr, pa: u64, held: fn()) -> PagingResult<()> {
    let (manager, pa) = (PagingManager::one_space(), PhysAddr::new(pa));
    let owed = match asid {
        None => manager.install_mapping(va, pa, 1, false),
        Some(asid) => manager.install_mapping_in_asid(asid, va, pa, 1, false),
    }?;
    held();
    owed.commit();
    Ok(())
}

/// Unmap `va`, in the same order.
pub fn unmap(asid: Option<u32>, va: VirtAddr, held: fn()) -> PagingResult<u64> {
    let manager = PagingManager::one_space();
    let (pa, owed) = match asid {
        None => manager.remove_mapping(va),
        Some(asid) => manager.remove_mapping_in_asid(asid, va),
    }?;
    held();
    owed.commit();
    Ok(pa.as_u64())
}

/// Unmap `count` pages of the running space from `start`, which is mapped,
/// with the invalidations folded into one as `unmap_range` does.
pub fn unmap_run(start: VirtAddr, count: usize) {
    let manager = PagingManager::one_space();
    let owed = (0..count as u64)
        .map(|i| VirtAddr::new(start.as_u64() + i * 4096))
        .filter_map(|va| manager.remove_mapping(va).ok())
        .map(|(_, owed)| owed)
        .reduce(|mut all, one| {
            all.absorb(one);
            all
        });
    if let Some(owed) = owed {
        owed.commit();
    }
}
