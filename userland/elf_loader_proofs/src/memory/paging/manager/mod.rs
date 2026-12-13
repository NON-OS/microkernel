// NONOS Operating System (AGPL-3.0-or-later)
//! The two lookups the mounted files call, answered from the model.

pub use crate::phys::{
    map_page_fresh_in_asid, map_page_in_asid, page_in_asid, translate_in_asid, with_page_in_asid,
};

pub mod api {
    pub use crate::phys::{
        map_page_fresh_in_asid, map_page_in_asid, note_relro_in_asid, translate_in_asid,
    };
}
