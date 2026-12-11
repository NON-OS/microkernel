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

//! The memory row.

use crate::paint::rail_fmt::mib_into;
use crate::paint::rail_metric::pair;
use crate::rail::mem::summarize;
use crate::rail::metrics::{Proc, Sample};

#[test]
fn a_memory_row_shows_what_the_kernel_handed_out_beside_its_total() {
    let mut b = [0u8; 48];
    let mut s = Sample::EMPTY;
    s.procs[0] = Proc { pid: 1, mem_kb: 64, ..Proc::EMPTY };
    s.n = 1;
    (s.mem_total_kb, s.mem_free_kb) = (8192, 4240);
    let m = summarize(s.live(), s.mem_total_kb, s.mem_free_kb);
    assert_eq!(pair(&mut b, m.used_kb, m.total_kb, mib_into), "3.8 MB / 8.0 MB");
    // The 64 KiB of the process is not the figure shown.
    assert_ne!(m.used_kb.value(), Some(s.live()[0].mem_kb));
}
