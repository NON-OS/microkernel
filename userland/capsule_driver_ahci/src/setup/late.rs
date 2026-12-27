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

//! Between the walk and the choice: ports that held something but had not
//! come up are asked again until the choice can be made (choose/wait.rs), so
//! a second drive that carries NONOS and answers late is still the one served.

use alloc::vec::Vec;

use super::walk::port_up;
use super::walked::Walk;
use crate::choose::{decide, late_rest_ms, Candidate, Decision};

/// A port that held something but had not come up when walked: its
/// controller's device, the controller's place in the walk, and the port.
#[derive(Clone, Copy)]
pub(super) struct Late {
    pub device_id: u64,
    pub controller: usize,
    pub port: u8,
}

/// Ask the late ports again until a disk that carries NONOS is up, none is
/// late, or the budget is spent with a disk to serve (choose/wait.rs). Each
/// ask brings a port up under its own timeouts, and the rest after it is
/// what is left of `late_rest_ms` once the ask is done.
pub(super) fn wait_for_late(w: &mut Walk, mut late: Vec<Late>) {
    let start = uptime_ms();
    loop {
        let cands: Vec<Candidate> = w.probed.iter().map(|p| p.cand).collect();
        if decide(&cands, late.len(), uptime_ms().saturating_sub(start)) != Decision::Wait {
            return;
        }
        let asked = uptime_ms();
        for at in core::mem::take(&mut late) {
            if port_up(&mut w.probed, &w.opened[at.controller], at).is_some() {
                late.push(at);
            }
        }
        let (spent, took) = (asked.saturating_sub(start), uptime_ms().saturating_sub(asked));
        let rest = late_rest_ms(spent).saturating_sub(took);
        if rest > 0 {
            let _ = nonos_libc::mk_idle_ms(rest);
        }
    }
}

fn uptime_ms() -> u64 {
    u64::try_from(nonos_libc::mk_uptime_ms()).unwrap_or(0)
}
