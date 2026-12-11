// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/fs/blockfs/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/fs/blockfs/dir_block.rs"]
pub mod dir_block;

#[path = "../../../../../../../src/fs/blockfs/dir_block_header.rs"]
pub mod dir_block_header;

#[path = "../../../../../../../src/fs/blockfs/dir_consts.rs"]
pub mod dir_consts;

#[path = "../../../../../../../src/fs/blockfs/dir_name_match.rs"]
pub mod dir_name_match;

#[path = "../../../../../../../src/fs/blockfs/read_u32.rs"]
pub mod read_u32;

#[path = "../../../../../../../src/fs/blockfs/read_u64.rs"]
pub mod read_u64;

#[path = "../../../../../../../src/fs/blockfs/write_u32.rs"]
pub mod write_u32;

#[path = "../../../../../../../src/fs/blockfs/write_u64.rs"]
pub mod write_u64;
