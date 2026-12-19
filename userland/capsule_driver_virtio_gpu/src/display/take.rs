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
//! Bring-up takeover: every scanout the host enabled, up to the
//! the outputs of wire, gets a surface at the size the host asked for, zeroed
//! and sent to the host whole, then set on its scanout and flushed. A
//! scanout is published only after the host accepts its first flush.

use alloc::vec::Vec;

use nonos_gfx_serve::{Panel, MAX_OUTPUTS};
use nonos_gfx_wire::Rect;

use super::gpu::{Gpu, Head};
use super::plug::Plug;
use super::show::area;
use crate::constants::VG_MAX_SCANOUTS;
use crate::device::cmd::set_scanout;
use crate::device::ControlQueue;
use crate::state::{FenceCounter, Health, ScanoutTable};

pub fn take(
    (q, fences): (ControlQueue, FenceCounter),
    device: (u64, u64),
    table: &ScanoutTable,
    panel: Panel,
) -> Result<Gpu, &'static str> {
    let heads = [const { None }; MAX_OUTPUTS];
    let (limbo, health, outputs) = (Vec::new(), Health::Live, 0);
    // The cursor plane is bring-up to add, once it knows its queue held.
    let (generation, next_id, cursor) = (1, 1, None);
    let mut g = Gpu {
        q,
        fences,
        device,
        heads,
        outputs,
        panel,
        generation,
        next_id,
        limbo,
        health,
        cursor,
        band: None,
    };
    for id in 0..VG_MAX_SCANOUTS as u32 {
        let Some(s) = table.get(id).filter(|s| s.enabled) else { continue };
        if g.outputs as usize == MAX_OUTPUTS {
            break;
        }
        let Some(head) = take_head(&mut g, id, s.width, s.height)? else { continue };
        g.heads[g.outputs as usize] = Some(head);
        g.outputs += 1;
    }
    if g.outputs == 0 {
        return Err("virtio-gpu: no scanout could be taken");
    }
    Ok(g)
}

fn take_head(
    gpu: &mut Gpu,
    scanout: u32,
    width: u32,
    height: u32,
) -> Result<Option<Head>, &'static str> {
    let Ok(shown) = gpu.make(width, height) else { return Ok(None) };
    // Flush the zeroed guest pages to the host before publishing the scanout.
    let whole = [Rect { x: 0, y: 0, width, height }];
    let rect = area(&whole[0]);
    let lit = gpu.send(&shown, &whole).is_ok()
        && set_scanout(&gpu.q, gpu.fences.issue(), scanout, shown.id, rect).is_ok();
    if !lit {
        gpu.give_back(shown);
        return Ok(None);
    }
    if gpu.flush_rects(&shown, &whole).is_err() {
        // The scanout already names this resource. A failed detach
        // leaves it for the bring-up reset, with the backing still mapped.
        set_scanout(&gpu.q, gpu.fences.issue(), scanout, 0, rect)?;
        gpu.give_back(shown);
        return Ok(None);
    }
    Ok(Some(Head { scanout, shown, hint: (width, height), plug: Plug::In }))
}
