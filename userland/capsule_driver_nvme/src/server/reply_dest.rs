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
//! Where a reply goes. The client of the kernel (pid 0) reads its replies on

//! Where a reply goes, by the sender of its request. Pure, and proven on the host
//! (nvme_proofs reply_dest_tests).

/// Where a reply to `sender` goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dest {
    Kernel,
    Sender(u32),
}

pub fn dest(sender: u32) -> Dest {
    match sender {
        0 => Dest::Kernel,
        pid => Dest::Sender(pid),
    }
}
