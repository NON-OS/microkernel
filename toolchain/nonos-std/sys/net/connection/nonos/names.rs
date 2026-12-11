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

// The process table of names off Direct (name_map.rs), behind a lock
// so every thread hands out and reads the same addresses.

use super::name_map::NameMap;
use super::transport::err;
use crate::io;
use crate::net::Ipv4Addr;
use crate::string::String;
use crate::sync::Mutex;

static NAMES: Mutex<NameMap> = Mutex::new(NameMap::new());

/// The address standing for `host` while the chosen network is not Direct.
pub(crate) fn stand_in(host: &str) -> io::Result<Ipv4Addr> {
    let mut names = NAMES.lock().unwrap_or_else(|e| e.into_inner());
    names.map(host).map(Ipv4Addr::from).ok_or_else(|| err("too many names in one process"))
}

/// The name `ip` stands for, if this process handed it out.
pub(crate) fn name_of(ip: [u8; 4]) -> Option<String> {
    let names = NAMES.lock().unwrap_or_else(|e| e.into_inner());
    names.name(ip).map(String::from)
}
