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

//! The virtio-net figure: 64 MiB over TCP to the sink tools/nonos-records
//! runs on the QEMU host, which the user network of QEMU puts at 10.0.2.2. The
//! sink answers one byte once it holds all of it, so the figure is what
//! reached the host, not what net.tcp had queued when the last send returned.

use alloc::format;
use alloc::vec;

use nonos_libc::{mk_idle_ms, mk_yield};

use crate::io::{self, Clock};
use crate::reader::Reader;
use crate::sock::{self, SEND_MAX};
use crate::stats::MIB;

const NAME: &str = "virtio_net_tcp_throughput";
const HOST: [u8; 4] = [10, 0, 2, 2];
const PORT: u16 = 5201;
const TOTAL: u64 = 64 * MIB;
/// The network may still be taking its address when the probe gets here:
/// a refused connect is asked again this many times, two seconds apart.
const TRIES: u32 = 5;
/// Refused sends in a row, each after a yield, before the run is given up.
const STALL: u32 = 1_000_000;

pub fn run(svc: u32, clock: Clock) {
    let h = match connected(svc) {
        Ok(h) => h,
        Err(e) => {
            let why = format!("connect to 10.0.2.2:{PORT} refused, net.sockets status {e}");
            return io::skipped(NAME, &why);
        }
    };
    let data = vec![0xA5u8; SEND_MAX];
    let (t0, mut sent, mut idle) = (clock.now(), 0u64, 0u32);
    while sent < TOTAL {
        let take = (TOTAL - sent).min(SEND_MAX as u64) as usize;
        match sock::send(svc, h, &data[..take]) {
            Ok(n) => (sent, idle) = (sent + n as u64, 0),
            Err(_) if idle < STALL => {
                idle += 1;
                let _ = mk_yield();
            }
            Err(e) => {
                sock::close(svc, h);
                return io::skipped(NAME, &format!("send stalled after {sent} B, status {e}"));
            }
        }
    }
    match Reader::new(svc, h).read_exact(1) {
        Ok(1) => io::rate(NAME, clock, sent, clock.now() - t0),
        _ => io::skipped(NAME, "the host sink never said it held all 64 MiB"),
    }
    sock::close(svc, h);
}

fn connected(svc: u32) -> Result<u32, u16> {
    let mut last = sock::NO_REPLY;
    for _ in 0..TRIES {
        let h = sock::stream(svc)?;
        match sock::connect(svc, h, HOST, PORT) {
            Ok(()) => return Ok(h),
            Err(e) => last = e,
        }
        sock::close(svc, h);
        let _ = mk_idle_ms(2_000);
    }
    Err(last)
}
