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

//! The boot arguments iBoot hands its boot object in x0, as XNU's
//! boot_args lays them out: revision and version, the virtual and physical
//! bases of the image's mapping, the memory size, the framebuffer, the
//! device tree's virtual address and size, then a command line whose length
//! depends on the revision. The layout is the one m1n1's xnuboot.h reads;
//! none of its code is used.
//!
//! The ADT is found at its virtual address less `virt_base` plus
//! `phys_base`. That arithmetic, and the tree's size, come from firmware, so
//! both are checked against the RAM `mem_size` says there is before any of
//! it is read.

/// Field offsets, by natural alignment of the C structure.
const REVISION: usize = 0;
const VIRT_BASE: usize = 8;
const PHYS_BASE: usize = 16;
const MEM_SIZE: usize = 24;
const TOP_OF_KERNEL_DATA: usize = 32;
const VIDEO: usize = 40;
const DEVTREE: usize = 96;
const DEVTREE_SIZE: usize = 104;
const CMDLINE: usize = 112;

/// The bytes the stage reads: everything before the command line.
pub const HEADER_LEN: usize = CMDLINE;
/// Revisions whose layout is known, and their command line lengths.
const CMDLINE_LEN: [usize; 3] = [256, 608, 1024];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootArgsError {
    /// Fewer bytes than the structure has.
    Short,
    /// A revision this stage does not know the layout of.
    UnknownRevision(u16),
    /// The device tree does not lie inside the RAM iBoot describes, or its
    /// address does not translate.
    DevtreeOutside,
    /// The top of what iBoot loaded is not in that RAM.
    TopOutside,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Video {
    pub base: u64,
    pub display: u64,
    pub stride: u64,
    pub width: u64,
    pub height: u64,
    pub depth: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BootArgs {
    pub revision: u16,
    pub virt_base: u64,
    pub phys_base: u64,
    pub mem_size: u64,
    pub top_of_kernel_data: u64,
    pub video: Video,
    /// The ADT's physical address and length.
    pub devtree: u64,
    pub devtree_size: u64,
    /// Where the command line starts and how long it may be.
    pub cmdline_len: usize,
}

fn u64_at(b: &[u8], at: usize) -> u64 {
    let mut v = [0u8; 8];
    v.copy_from_slice(&b[at..at + 8]);
    u64::from_le_bytes(v)
}

/// The boot arguments in `raw`, the bytes at the address iBoot put in x0.
pub fn parse(raw: &[u8]) -> Result<BootArgs, BootArgsError> {
    if raw.len() < HEADER_LEN {
        return Err(BootArgsError::Short);
    }
    let revision = u16::from_le_bytes([raw[REVISION], raw[REVISION + 1]]);
    let cmdline_len = match revision {
        1..=3 => CMDLINE_LEN[usize::from(revision) - 1],
        r => return Err(BootArgsError::UnknownRevision(r)),
    };
    let virt_base = u64_at(raw, VIRT_BASE);
    let phys_base = u64_at(raw, PHYS_BASE);
    let mem_size = u64_at(raw, MEM_SIZE);
    let video = Video {
        base: u64_at(raw, VIDEO),
        display: u64_at(raw, VIDEO + 8),
        stride: u64_at(raw, VIDEO + 16),
        width: u64_at(raw, VIDEO + 24),
        height: u64_at(raw, VIDEO + 32),
        depth: u64_at(raw, VIDEO + 40),
    };
    let devtree_virt = u64_at(raw, DEVTREE);
    let devtree_size = u64::from(u32::from_le_bytes([
        raw[DEVTREE_SIZE],
        raw[DEVTREE_SIZE + 1],
        raw[DEVTREE_SIZE + 2],
        raw[DEVTREE_SIZE + 3],
    ]));
    let devtree = devtree_virt
        .checked_sub(virt_base)
        .and_then(|off| off.checked_add(phys_base))
        .ok_or(BootArgsError::DevtreeOutside)?;
    let ram_end = phys_base.checked_add(mem_size).ok_or(BootArgsError::DevtreeOutside)?;
    let tree_end = devtree.checked_add(devtree_size).ok_or(BootArgsError::DevtreeOutside)?;
    if devtree_size == 0 || devtree < phys_base || tree_end > ram_end {
        return Err(BootArgsError::DevtreeOutside);
    }
    // What the stage carries is looked for up to here, and the arena placed
    // from here on.
    let top_of_kernel_data = u64_at(raw, TOP_OF_KERNEL_DATA);
    if top_of_kernel_data < phys_base || top_of_kernel_data > ram_end {
        return Err(BootArgsError::TopOutside);
    }
    Ok(BootArgs {
        revision,
        virt_base,
        phys_base,
        mem_size,
        top_of_kernel_data,
        video,
        devtree,
        devtree_size,
        cmdline_len,
    })
}
