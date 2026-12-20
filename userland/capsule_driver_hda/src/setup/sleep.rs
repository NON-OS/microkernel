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

//! The driver's half of a sleep, every grant kept. `suspend` leaves the
//! controller with every engine stopped, held in reset and unable to master
//! the bus. `resume` brings it back from whatever a sleep left: memory
//! decoding on and bus mastering off, the controller and the link reset,
//! bus mastering on only then, the verb rings named again, and the codec
//! programmed again with its outputs muted and no stream running, as the
//! bring-up leaves it. A codec that stopped answering is put right the same
//! way (`server::runner::codec_reset`).

use super::config::{enable_bus_master, enable_memory};
use super::ring::position_buffer;
use super::take::link_up;
use super::Driver;
use crate::controller::codec::program::program;
use crate::controller::corb;
use crate::controller::quiesce::quiesce;
use crate::controller::verb::Link;
use crate::error::HdaResult;

/// Best-effort as the teardown is: bus mastering goes off whether or not
/// every engine read stopped, and the first failure is reported.
pub fn suspend(d: &Driver) -> HdaResult<()> {
    let stopped = quiesce(d.regs);
    d.handles.bus_master_off();
    stopped
}

pub fn resume(d: &mut Driver) -> HdaResult<()> {
    let (id, epoch) = d.handles.claim();
    enable_memory(id, epoch)?;
    let (_, codec_mask) = link_up(d.dev, epoch, d.regs, d.handles.mmio_len())?;
    enable_bus_master(id, epoch)?;
    let rings = corb::init(d.regs, d.corb.device_addr, d.rirb.device_addr);
    d.link = Link::new(d.regs, d.corb.user_va, d.rirb.user_va, rings.entries);
    d.codec_mask = codec_mask;
    d.status.plugged = program(&mut d.link, &d.codec, &d.plan, d.stream_tag)?;
    d.posbuf_va = position_buffer(d.regs, &d.dev, &d.bdl, d.stream_gi);
    Ok(())
}
