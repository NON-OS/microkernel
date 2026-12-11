// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../../../src/memory/phys/bitmap/index.rs"]
pub mod index;

#[path = "../../../../../../../../src/memory/phys/bitmap/view.rs"]
pub mod view;

pub(super) use view::Bits;
