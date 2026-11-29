// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel's address types, permissions and `asid_store`, over the
//! `phys` model in place of the paging manager and the directmap.

pub mod addr;
pub mod frame_alloc;
pub mod layout;
pub mod paging;

#[path = "../../../../src/memory/asid_store/mod.rs"]
pub mod asid_store;
