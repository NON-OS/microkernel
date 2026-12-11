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

use nonos_libc::slice::service::service_lookup_into;

const COMPOSITOR_SERVICE: &[u8] = b"compositor";

pub fn lookup_compositor_port() -> Result<u32, &'static str> {
    let mut pid: u32 = 0;
    let mut port: u32 = 0;
    let rc = service_lookup_into(&COMPOSITOR_SERVICE, Some(&mut port), Some(&mut pid));
    if rc < 0 || pid == 0 || port == 0 {
        return Err("compositor service not announced");
    }
    Ok(port)
}
