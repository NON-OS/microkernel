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

//! The volume as the kernel holds it, for one test at a time: the key, the
//! size, a restart after a cut, and the reclaim the kernel runs when a write
//! finds no room (src/fs/blockfs_volume/reclaim.rs), made of the same calls.

use std::sync::{Mutex, MutexGuard};

use crate::disk::{self, Disk};
use crate::fs::blockfs::reclaim::{install, reach, room, Blocks, WalkError};
use crate::fs::blockfs::{self, BlockFsError, BlockFsMount, HEADER_RING_SECTORS, MODE_DIR};
use crate::fs::cryptoblock::{self, PLAIN_BLOCK_BYTES};

pub const KEY: [u8; 32] = [0x5A; 32];
/// The header ring and 512 blocks: small enough that a workload of 200
/// calls runs out of fresh blocks and reclaims, so reused blocks are cut too.
pub const SECTORS: u64 = HEADER_RING_SECTORS + 512;

static ONE: Mutex<()> = Mutex::new(());

/// Cryptoblock keeps its window and held run in statics: one test at a time.
pub fn one_at_a_time() -> MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// What a boot finds after the power came back: nothing held, the window
/// opened again, no reclaimed blocks remembered.
pub fn restart(disk: Disk) {
    disk::install(disk);
    cryptoblock::drop_held(true);
    let opened = cryptoblock::set_window(0, SECTORS);
    assert!(opened.is_ok(), "window refused: {opened:?}");
}

/// Forget what an earlier reclaim freed: every block below the bump pointer
/// counts as reached, so the pool holds nothing, as after a boot.
pub fn forget_reclaim(mount: &BlockFsMount) {
    install(mount, &[(HEADER_RING_SECTORS, mount.superblock.free_lba)]);
}

struct Sealed;

impl Blocks for Sealed {
    type Error = BlockFsError;
    fn node(&mut self, lba: u64) -> Result<(bool, u64), BlockFsError> {
        let n = blockfs::read_node(&KEY, lba)?;
        Ok((n.mode & MODE_DIR != 0, n.first_record_lba))
    }
    fn block(&mut self, lba: u64) -> Result<[u8; PLAIN_BLOCK_BYTES], BlockFsError> {
        cryptoblock::read(&KEY, lba).map_err(BlockFsError::CryptoBlock)
    }
}

/// The reclaim of the kernel volume: flush what is held, walk from the
/// root, free what the walk did not reach. Returns the blocks freed.
pub fn reclaim(mount: &BlockFsMount) -> Result<u64, BlockFsError> {
    cryptoblock::flush_held().map_err(BlockFsError::CryptoBlock)?;
    let sb = &mount.superblock;
    match reach(&mut Sealed, sb.root_lba, HEADER_RING_SECTORS, sb.free_lba) {
        Ok(r) => {
            assert!(r.nodes >= 1 && r.reads >= r.nodes, "a walk reads every node it reaches");
            let freed = install(mount, &r.runs);
            assert_eq!(room(mount), freed, "the pool holds what the reclaim freed");
            Ok(freed)
        }
        Err(WalkError::Read(e)) => Err(e),
        Err(WalkError::Shape) => Err(BlockFsError::InvalidRecord),
    }
}
