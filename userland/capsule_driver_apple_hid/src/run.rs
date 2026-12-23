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

//! The loop of the driver. A transport that is not up yet, or that went
//! down, is waited for: the keyboard is built in, so it is never gone.

use nonos_libc::mk_idle_ms;

use crate::read::buffer;
use crate::turn::Driver;

pub fn run() -> ! {
    let mut buf = buffer();
    let mut driver = Driver::default();
    loop {
        let ms = driver.turn(&mut buf);
        let _ = mk_idle_ms(ms);
    }
}
