// NONOS Operating System (AGPL-3.0-or-later)
//! `LoadedSegment`, which load_segment returns, from the kernel tree.

#[path = "../../../../../src/elf/loader/image/segment.rs"]
mod segment;
pub use segment::LoadedSegment;
