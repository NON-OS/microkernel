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

//! TCP streams from the host peer: intact, and carried across threads.

use super::run::report;

/// A peer on the host (10.0.2.2 under QEMU, port 4590) sends 256 KiB, byte i
/// being (i * 31 + 7) mod 256. Every byte must arrive, read through buffers of
/// odd sizes, half of them in nonblocking mode, where a read that lapses used
/// to lose what the service had already taken. With no peer it says SKIP.
pub(super) fn tcp_stream_intact() {
    use std::io::Read;
    const TOTAL: usize = 256 * 1024;
    let peer: std::net::SocketAddr = "10.0.2.2:4590".parse().expect("address");
    let mut s = match std::net::TcpStream::connect_timeout(&peer, std::time::Duration::from_secs(5))
    {
        Ok(s) => s,
        Err(e) => {
            println!(
                "NONOS spawn proof SKIP tcp stream intact: {}",
                crate::local_peer::why(peer, &e)
            );
            return;
        }
    };
    let result = (|| -> Result<String, String> {
        match s.set_nodelay(false) {
            Err(e) if e.kind() == std::io::ErrorKind::Unsupported => {}
            other => return Err(format!("set_nodelay(false) gave {other:?}, not Unsupported")),
        }
        let sizes = [1usize, 3, 17, 512, 1536, 4096, 40000];
        let mut got = Vec::with_capacity(TOTAL);
        let mut turn = 0usize;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while got.len() < TOTAL {
            if std::time::Instant::now() > deadline {
                return Err(format!("only {} of {TOTAL} bytes in 120 s", got.len()));
            }
            let nonblocking = turn % 2 == 1;
            s.set_nonblocking(nonblocking).map_err(|e| format!("{e:?}"))?;
            let mut buf = vec![0u8; sizes[turn % sizes.len()]];
            turn += 1;
            match s.read(&mut buf) {
                Ok(0) => return Err(format!("the stream ended after {} bytes", got.len())),
                Ok(n) => got.extend_from_slice(&buf[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(2))
                }
                Err(e) => return Err(format!("read after {} bytes: {e:?}", got.len())),
            }
        }
        if let Some(i) = (0..TOTAL).find(|&i| got[i] != ((i * 31 + 7) % 256) as u8) {
            return Err(format!("byte {i} differs: a read lost or reordered data"));
        }
        Ok(format!("{TOTAL} bytes intact over {turn} reads, half nonblocking"))
    })();
    report("tcp stream intact", result);
}

/// A stream opened on this thread, half read on a worker that then ends, the
/// rest read here after the reaper of the socket service has had its turn. Each
/// thread is a pid of its own on NONOS, so this shows net.sockets takes a
/// socket from any thread of the process that made it, and keeps it until
/// the process, not the thread, ends. The host peer serves one connection at
/// a time, so this one waits out the connection of the last check.
pub(super) fn tcp_across_threads() {
    use std::io::Read;
    const TOTAL: usize = 256 * 1024;
    const HALF: usize = TOTAL / 2;
    let peer: std::net::SocketAddr = "10.0.2.2:4590".parse().expect("address");
    let s = match std::net::TcpStream::connect_timeout(&peer, std::time::Duration::from_secs(5)) {
        Ok(s) => s,
        Err(e) => {
            println!(
                "NONOS spawn proof SKIP tcp stream across threads: {}",
                crate::local_peer::why(peer, &e)
            );
            return;
        }
    };
    let result = (|| -> Result<String, String> {
        let worker =
            std::thread::spawn(move || -> Result<(std::net::TcpStream, Vec<u8>), String> {
                let mut s = s;
                let mut first = vec![0u8; HALF];
                s.read_exact(&mut first).map_err(|e| format!("read on the worker: {e:?}"))?;
                Ok((s, first))
            });
        let (mut s, mut got) = worker.join().map_err(|_| "worker panicked".to_string())??;
        std::thread::sleep(std::time::Duration::from_millis(2500));
        s.set_read_timeout(Some(std::time::Duration::from_secs(60)))
            .map_err(|e| format!("{e:?}"))?;
        let mut rest = vec![0u8; TOTAL - HALF];
        s.read_exact(&mut rest).map_err(|e| format!("read here after the worker ended: {e:?}"))?;
        got.extend_from_slice(&rest);
        if let Some(i) = (0..TOTAL).find(|&i| got[i] != ((i * 31 + 7) % 256) as u8) {
            return Err(format!("byte {i} differs"));
        }
        match s.read(&mut [0u8; 16]) {
            Ok(0) => {}
            other => return Err(format!("after every byte, {other:?}, not the end of the stream")),
        }
        Ok(format!("{HALF} bytes read on a worker that then ended, {} here after a reap, then end of stream", TOTAL - HALF))
    })();
    report("tcp stream across threads", result);
}
