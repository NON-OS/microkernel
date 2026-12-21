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

//! The display buffer of the band's plane, carved once from the end of
//! plane 1's run (SKL PRM Vol 2c, PLANE_BUF_CFG and PLANE_WM per plane,
//! 0x100 apart): plane 1's watermark levels that no longer fit its smaller
//! run are turned off, and a mode set that rewrote plane 1's run takes an
//! overlapping band run away.

use super::access::Mmio;
use super::band_plane::{BLOCKS, PLANE};
use super::ddb::Run;
use super::error::Error;
use super::pipe::Pipe;
use super::wm::Level;
use super::wm_write::plane_buf_cfg;

fn plane2_buf_cfg(p: Pipe) -> u32 {
    plane_buf_cfg(p) + 0x100
}
fn plane_wm(p: Pipe, plane: u32, level: u32) -> u32 {
    0x7_0240 + 0x1000 * p.index() + 0x100 * (plane - 1) + 4 * level
}
fn plane_wm_trans(p: Pipe, plane: u32) -> u32 {
    0x7_0268 + 0x1000 * p.index() + 0x100 * (plane - 1)
}

/// Plane 1's run less its last `BLOCKS`, and the band's; None when plane
/// 1 would keep less than four times the band's share.
pub fn carve(run: Run) -> Option<(Run, Run)> {
    if run.len() < BLOCKS * 5 {
        return None;
    }
    let cut = run.end - BLOCKS;
    Some((Run { start: run.start, end: cut }, Run { start: cut, end: run.end }))
}

/// Plane 1's level registers for a run of `share` blocks: a level whose
/// blocks no longer fit is off, and every level above it.
pub fn trim(levels: [u32; 8], share: u32) -> [u32; 8] {
    let mut out = [0u32; 8];
    for (o, &l) in out.iter_mut().zip(levels.iter()) {
        let (on, blocks) = (l & (1 << 31) != 0, l & 0x3FF);
        if !on || blocks >= share {
            break;
        }
        *o = l;
    }
    out
}

/// Give plane 2 its run out of plane 1's, latched with plane 1's next
/// PLANE_SURF and plane 2's first. None of plane 1's own run changes when
/// firmware gave it too little to share.
pub fn carve_regs(m: &mut dyn Mmio, p: Pipe) -> Result<(), Error> {
    let (one, two) = carve(Run::of(m.read(plane_buf_cfg(p)))).ok_or(Error::Layout)?;
    let levels: [u32; 8] = core::array::from_fn(|l| m.read(plane_wm(p, 1, l as u32)));
    for (l, v) in trim(levels, one.len()).iter().enumerate() {
        m.write(plane_wm(p, 1, l as u32), *v);
    }
    m.write(plane_buf_cfg(p), one.cfg());
    m.write(plane2_buf_cfg(p), two.cfg());
    let level0 = Level { enabled: true, lines: 1, blocks: BLOCKS };
    m.write(plane_wm(p, PLANE, 0), level0.reg());
    for l in 1..8 {
        m.write(plane_wm(p, PLANE, l), 0);
    }
    m.write(plane_wm_trans(p, PLANE), 0);
    Ok(())
}

/// Whether plane 2 still holds a run of its own beside plane 1's, after a
/// mode set rewrote plane 1's; one that now overlaps it is taken away.
pub fn still_carved(m: &mut dyn Mmio, p: Pipe) -> bool {
    let (one, two) = (Run::of(m.read(plane_buf_cfg(p))), Run::of(m.read(plane2_buf_cfg(p))));
    let apart = two.end <= one.start || one.end <= two.start;
    if two.is_empty() || !apart {
        m.write(plane2_buf_cfg(p), 0);
        return false;
    }
    true
}
