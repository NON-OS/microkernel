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

//! A full store as the core sees it: the vfs answers a write past its room
//! with ENOSPC, its client says that "no space left" (app_skeleton
//! clients/vfs/errmsg.rs, held in desktop_proofs), and the personality
//! gives the program ENOSPC again (file/held/store_err.rs), as Linux does.
//! The pinned core, given ENOSPC on a full volume, answers a store error
//! the window says as no room (simplex_ui_proofs setup_tests).

#[path = "../../../capsule_linux/src/linux/file/held/store_err.rs"]
mod store_err;

use crate::linux::abi::errno;

#[test]
fn a_full_store_reaches_the_program_as_enospc() {
    assert_eq!(store_err::errno_of("no space left"), errno::ENOSPC);
    assert_eq!(errno::ENOSPC, 28, "Linux's ENOSPC, the one the core's SQLite reads as full");
    assert_eq!(store_err::errno_of("too large"), errno::EFBIG);
    assert_eq!(store_err::errno_of("something else"), errno::EIO);
}
