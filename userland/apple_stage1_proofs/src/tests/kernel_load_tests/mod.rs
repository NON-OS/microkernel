// NONOS Operating System (AGPL-3.0-or-later)
//! The stage's placement of the admitted kernel (nonos-apple-stage1
//! kernel_load.rs): every rule it shares with the UEFI loader, every rule
//! it adds, and the block it picks.

use crate::kernel_load::{read, writes, Layout, Unplaceable, BLOCK, MAX_KERNEL_SIZE};
use crate::kernel_load_place::place;

mod shared;
use shared::*;

const RAM: u64 = 0x100_0000_0000;
const RAM_END: u64 = RAM + (2 << 30);
const TOP: u64 = RAM + 0x0500_0000;

mod ceiling;
mod elf_header;
mod entry;
mod placement;
mod placement_edges;
mod program_headers;
mod segments;
mod window;
