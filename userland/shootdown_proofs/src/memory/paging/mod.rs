// NONOS Operating System (AGPL-3.0-or-later)
pub mod manager;
pub mod tlb;

pub mod constants {
    use crate::arch::paging::descriptor::VALID;

    pub const PAGE_SIZE_4K: usize = 4096;
    pub const KERNEL_PML4_START: usize = 256;

    pub fn pml4_index(va: u64) -> usize {
        (va >> 39) as usize & 0x1FF
    }
    pub fn pt_index(va: u64) -> usize {
        (va >> 12) as usize & 0x1FF
    }
    pub fn pte_is_present(entry: u64) -> bool {
        entry & VALID != 0
    }
    pub fn pte_address(entry: u64) -> u64 {
        entry & !0xFFF
    }
}

pub mod entry_store {
    pub fn store(slot: &mut u64, value: u64) {
        *slot = value;
    }
}

pub mod error {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum PagingError {
        AddressSpaceNotFound,
        AlreadyMapped,
        InvalidPageSize,
        PtNotPresent,
    }
    pub type PagingResult<T> = Result<T, PagingError>;
}
