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

//! Everything the board needs, read with the calls this window already has.

mod ask;
mod boot;
mod clock;
mod live;
mod programs;
mod registry;
mod route;
mod rules;
mod transport;

use super::check::pcr9;
use super::judge::facts::Facts;
use super::judge::signed::Signed;
use super::judge::Board;
use crate::about::data::own;

pub use ask::{answer, send};
pub use clock::{clock, uptime as uptime_ms};
pub use live::live_inputs;
pub use registry::{admissions, admitted_caps};

/// One sample. The boot values do not change while the machine runs; they
/// are read again all the same, so the board never shows a remembered one.
pub fn sample() -> Facts {
    let (route, report) = route::route();
    Facts {
        loader: boot::loader(),
        record: boot::record(),
        rollback: boot::rollback(),
        trees: boot::trees(),
        programs: programs::programs(),
        registry: registry::root(),
        route,
        report,
        dma: own::dma(),
        keeps: nonos_libc::keeping(),
        live: rules::live(),
        now_ms: clock::uptime(),
        format: live::kernel_format(),
    }
}

pub fn board(f: &Facts, signed: &Signed) -> Board {
    super::judge::board(f, signed, |r, t| pcr9(&r.kernel, &t.root))
}
