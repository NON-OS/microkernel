// NONOS Operating System (AGPL-3.0-or-later)
//! The model's frames are host memory, named by their host address, so the
//! directmap starts at zero and reaches the whole host user half.

pub const DIRECTMAP_BASE: u64 = 0;
pub const DIRECTMAP_SIZE: u64 = 1 << 47;
