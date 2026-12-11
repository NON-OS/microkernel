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

//! Reading the instance index of this capsule from argv (protocol::instance).

use nonos_libc::slice::bytes::args_into;

use crate::protocol::instance;

/// The index argv names (`protocol::instance`): no argv is instance 0, and
/// argv that cannot be read is no instance, never the first one. Set
/// before anything replies, since a reply goes to the endpoint of the index.
pub fn own_index() -> Option<usize> {
    let needed = args_into(&mut []);
    if needed <= 0 {
        instance::set(0);
        return Some(0);
    }
    let mut buf = alloc::vec![0u8; needed as usize];
    let got = usize::try_from(args_into(&mut buf[..])).ok().filter(|g| *g > 0)?;
    let n = instance::parse(&buf[..got.min(buf.len())])?;
    instance::set(n);
    Some(n)
}
