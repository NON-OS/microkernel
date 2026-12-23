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

//! The tools partition of the stick as an installer reads it: the two
//! checked kernel calls behind `nonos_disk`'s source, each answer read by
//! its rule (adr/0024, region, "On an installed disk"). The kernel admits
//! the two disk installers alone; any other caller is EPERM.

use nonos_disk::{list_answer, read_answer, Listed, ReadAnswer, ToolsSource, EAGAIN, LISTED_LEN};
use nonos_libc::mk_yield;
use nonos_libc::toolchain::{mk_toolchain_list, mk_toolchain_read, TOOLCHAIN_ENTRY_LEN};

const _: () = assert!(TOOLCHAIN_ENTRY_LEN == LISTED_LEN);

/// Reads of one range while the kernel answers EAGAIN, a yield between
/// each: vfs holds the claim on the hashes of a bundle only while it reads
/// them, once a boot. Past this the copy fails rather than spin.
const TRIES: usize = 4096;

/// The bundles the running kernel serves.
pub struct KernelTools;

impl ToolsSource for KernelTools {
    fn listed(&mut self, index: u64) -> Result<Option<Listed>, i64> {
        let mut raw = [0u8; TOOLCHAIN_ENTRY_LEN];
        list_answer(mk_toolchain_list(index, &mut raw), &raw)
    }

    fn read(&mut self, index: u64, offset: u64, out: &mut [u8]) -> Result<(), i64> {
        for _ in 0..TRIES {
            match read_answer(mk_toolchain_read(index, offset, out), out.len()) {
                ReadAnswer::Whole => return Ok(()),
                ReadAnswer::Again => {
                    let _ = mk_yield();
                }
                ReadAnswer::Failed(errno) => return Err(errno),
            }
        }
        Err(EAGAIN)
    }
}
