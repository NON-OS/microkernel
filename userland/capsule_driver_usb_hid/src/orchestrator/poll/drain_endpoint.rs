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

//! The reports one endpoint has ready, read in one poll up to a bound so no
//! device holds the loop.

use crate::descriptors::HidKind;
use crate::orchestrator::enumerate::HidEndpoint;
use crate::state::State;
use crate::xhci::{interrupt_in, missed};

use super::constants::PAD_REPORT_MAX;
use super::feed_report::feed_report;
use super::read_len::{read_len, report_read_len};

/// Reports read from one endpoint in one poll at most. A device that always
/// has another ready held the loop on its endpoint: no other device, no
/// request and no key repeat was served while it streamed.
const REPORTS_PER_POLL: u32 = 16;

/// What one poll's reads of one endpoint, or of every endpoint, came to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drained {
    /// A report came.
    pub heard: bool,
    /// The controller driver answered a read with an error, as it can for
    /// an endpoint whose device went away: the ports are looked at soon.
    pub failed: bool,
    /// The root port of a device a read had no answer for: the controller
    /// driver did not answer, so the device is forgotten and taken up afresh.
    pub missed: Option<u8>,
}

impl Drained {
    /// What two reads came to together.
    pub fn with(self, other: Drained) -> Drained {
        Drained {
            heard: self.heard || other.heard,
            failed: self.failed || other.failed,
            missed: self.missed.or(other.missed),
        }
    }
}

/// Read the endpoint if it is due at `now_ms` (`Pace`); whether a report
/// came, and whether a read failed. The buffer is cleared once each report
/// is handed on: it lives as long as the driver, and the keys a keyboard
/// last held stayed in it.
pub(super) fn drain_endpoint(
    state: &mut State,
    ep: &mut HidEndpoint,
    buf: &mut [u8; PAD_REPORT_MAX],
    now_ms: u64,
) -> Drained {
    let mut drained = Drained::default();
    if !ep.pace.due(now_ms) {
        return drained;
    }
    let len = match ep.kind {
        HidKind::Report | HidKind::Gamepad => report_read_len(ep.max_packet),
        HidKind::Keyboard | HidKind::Mouse => read_len(ep.max_packet),
    };
    for _ in 0..REPORTS_PER_POLL {
        match interrupt_in(ep.port, ep.slot, ep.dci, len, buf) {
            Ok(Some(n)) => {
                feed_report(state, ep, buf, n);
                buf.fill(0);
                drained.heard = true;
            }
            Ok(None) => break,
            Err(e) => {
                drained.failed = true;
                if missed(&e) {
                    drained.missed = Some(ep.root_port);
                }
                break;
            }
        }
    }
    ep.pace.asked(now_ms, drained.heard);
    drained
}
