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

use super::job::PingJob;
use super::IP_SERVICE;

pub enum Probe {
    Reply(u64),
    NoRoute,
    NotReady,
    Unreachable,
    Timeout,
    SendFailed,
}

pub fn lookup_ip_service() -> Option<u32> {
    let mut port = 0u32;
    let mut pid = 0u32;
    let rc = service_lookup_into(IP_SERVICE.as_ref(), Some(&mut port), Some(&mut pid));
    if rc < 0 || port == 0 {
        return None;
    }
    Some(port)
}

pub fn probe(port: u32, dst: [u8; 4], seq: u16) -> Probe {
    let mut job = PingJob::new(port, dst, seq);
    loop {
        if let Some(result) = job.step_once() {
            return result;
        }
    }
}
