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

//! The chosen port and its controller kept, and every other port stopped and
//! every other controller released.

use alloc::vec::Vec;

use super::walked::Walk;
use crate::choose::{choose, Candidate};
use crate::constants::timing::COMMAND_MS;
use crate::controller::scan_ports;
use crate::engine::{park, retire};
use crate::error::{AhciError, AhciResult};
use crate::log::Line;
use crate::setup::Driver;

/// Keep the chosen port and its controller; hand back everything else. Every
/// other port is stopped before any controller is released, so no port is
/// still running when its controller's claim goes away. On the controller
/// kept it is parked: its regions are unmapped by hand, since the port
/// served keeps Bus Master on. On one that goes back whole it is retired:
/// its regions are left to the release, which frees them after Bus Master.
///
/// With no disk up the attempt fails. The error is the first port that held
/// something and failed (a disk still busy spinning up, a link still
/// negotiating), and the bring-up schedule runs again for it; else `NoDisk`,
/// every port having said it holds no disk, which ends the bring-up
/// (`exit_code::settled`); with no controller opened, the first controller's
/// error. Every controller is released by then (dropping `w`).
pub(super) fn serve(mut w: Walk) -> AhciResult<Driver> {
    let cands: Vec<Candidate> = w.probed.iter().map(|p| p.cand).collect();
    let Some(c) = choose(&cands) else {
        if w.opened.is_empty() {
            return Err(w.first_error.unwrap_or(AhciError::DeviceNotFound));
        }
        return Err(w.first_port_error.unwrap_or(AhciError::NoDisk));
    };
    let keep = cands[c.index].controller;
    let mut block = w.probed.swap_remove(c.index).port;
    // Served now, so each command has the full budget, not the walk's.
    block.command_ms = COMMAND_MS;
    for p in w.probed.drain(..) {
        let regs = w.opened[p.cand.controller].regs;
        if p.cand.controller == keep {
            park(p.port, regs);
        } else {
            retire(p.port, regs);
        }
    }
    let ctl = w.opened.swap_remove(keep);
    drop(w.opened);
    Line::new()
        .text(b"serving port ")
        .num(u64::from(cands[c.index].port))
        .text(if c.fallback {
            b" (no disk holds a system store; the first one found): "
        } else {
            b" (the system disk): "
        })
        .text(block.names.model())
        .send();
    /*
     * The walk scanned before any port had FIS receive on, when PxSIG still
     * read 0xFFFFFFFF; scan again so port_list reports what the ports are now.
     */
    let ports = scan_ports(ctl.regs, ctl.info.pi, ctl.info.port_count);
    Ok(Driver { handles: ctl.handles, regs: ctl.regs, info: ctl.info, ports, block: Some(block) })
}
