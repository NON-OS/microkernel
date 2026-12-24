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

//! A queue's memory the kernel would not grant, said in plain words. On a
//! machine with little memory free the grant for the admin or I/O queues
//! is refused; the attempt fails as any refused grant does, and this line
//! comes first so the person reading the log knows why the disk is not
//! used. The host memory buffer is not one of these: it is optional, and
//! a refused one only goes without.

use crate::error::{NvmeError, NvmeResult};
use crate::log::{emit, Line};

pub fn said<T>(r: NvmeResult<T>, what: &[u8]) -> NvmeResult<T> {
    if let Err(NvmeError::BrokerCallFailed) = r {
        let mut line = Line::new();
        line.text(b"the kernel refused the memory for the disk's ")
            .text(what)
            .text(b"; too little memory is free, so the disk is not used");
        emit(&mut line);
    }
    r
}
