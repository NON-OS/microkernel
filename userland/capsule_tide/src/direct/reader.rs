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
//! Model files read by the drive straight into the read surface
//! (docs/kernel/tide-direct-read.md), checked block by block (`checked`).

use super::checked::{Checked, Fail, Source};
use super::ready::Ready;
use super::surface::Surface;
use core::sync::atomic::{AtomicU64, Ordering};
use nonos_libc::{mk_data_import_read, mk_uptime_ms, mk_yield};

/// The direct reader: the read surface, asked again while the disk is not
/// ready, checked.
pub type Direct = Checked<Ready<Surface>>;

/// How long the disk is given to be ready, from the first EAGAIN, in ms.
const READY_MS: u64 = 120_000;

/// The uptime past which an EAGAIN is a refusal; 0 before the first.
static UNTIL: AtomicU64 = AtomicU64::new(0);

/// The reader for a model files as (bytes, sha256): the read surface,
/// each file read whole through it once and checked, `tick` as
/// `Checked::open` calls it.
pub fn open(files: &[(u64, [u8; 32])], tick: &mut dyn FnMut(u64, u64)) -> Result<Direct, Fail> {
    let source = Ready { source: Surface::new().map_err(Fail::Refused)?, wait };
    Checked::open(source, files, tick)
}

/// Yields once and answers whether the disk is still within READY_MS of
/// its first EAGAIN.
fn wait() -> bool {
    let now = mk_uptime_ms().max(0) as u64;
    let until = match UNTIL.compare_exchange(0, now + READY_MS, Ordering::AcqRel, Ordering::Acquire)
    {
        Ok(_) => now + READY_MS,
        Err(set) => set,
    };
    mk_yield();
    now < until
}

impl Source for Surface {
    /// The drive writes `len` bytes of the `bytes`-long import from `at`
    /// into the surface.
    fn fill(&mut self, bytes: u64, at: u64, len: u64) -> Result<(), i64> {
        match mk_data_import_read(self.handle, bytes, at, len) {
            n if n >= 0 && n as u64 == len => Ok(()),
            n if n < 0 => Err(n),
            _ => Err(-5),
        }
    }

    fn view(&mut self, n: usize) -> &[u8] {
        Surface::view(self, n)
    }
}
