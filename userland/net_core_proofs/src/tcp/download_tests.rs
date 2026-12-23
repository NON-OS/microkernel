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
//! A download over a bad link: 5% of frames lost, some reordered, and a
//! reader that stops for a while so the window closes. The bytes arrive
//! whole and in order, and the stack does not spin: the frames it sends
//! stay near what the data needs, and a closed window costs a few probes.

use smoltcp::socket::tcp::{Socket, State};
use smoltcp::time::Duration;

use super::link::Link;
use super::pair::Pair;

/// A connection's receive buffer as net.core opens one (open_socket.rs).
const RX_BYTES: usize = 64 * 1024;
/// What the far end has to send.
const BODY: usize = 256 * 1024;
/// How often the stack is polled while a transfer runs.
const POLL: Duration = Duration::from_millis(5);

fn byte(i: usize) -> u8 {
    (i * 31 % 251) as u8
}

/// What one download came to.
struct Download {
    got: Vec<u8>,
    frames: usize,
    frames_while_closed: usize,
    took: Duration,
}

/// Fetch `BODY` bytes over `link`; the reader takes nothing from `pause_at`
/// bytes for `pause`.
fn download(link: Link, pause_at: usize, pause: Duration) -> Download {
    let mut p = Pair::sized_over(link, RX_BYTES, 16 * 1024);
    let (mut sent, mut got) = (0usize, Vec::with_capacity(BODY));
    let (mut took, mut paused) = (Duration::ZERO, Duration::ZERO);
    let mut frames_while_closed = 0;
    let mut buf = [0u8; 4096];
    let start = p.link.sent;
    while got.len() < BODY && took < Duration::from_secs(600) {
        let server = p.sockets.get_mut::<Socket>(p.server);
        while sent < BODY && server.can_send() {
            let chunk: Vec<u8> = (sent..BODY.min(sent + 1024)).map(byte).collect();
            match server.send_slice(&chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => sent += n,
            }
        }
        let reading = got.len() < pause_at || paused >= pause;
        let client = p.sockets.get_mut::<Socket>(p.client);
        if reading {
            while let Ok(n @ 1..) = client.recv_slice(&mut buf) {
                got.extend_from_slice(&buf[..n]);
            }
        } else {
            paused += POLL;
        }
        let before = p.link.sent;
        p.step(POLL);
        if !reading && paused > Duration::from_secs(5) {
            frames_while_closed += p.link.sent - before;
        }
        took += POLL;
    }
    assert_eq!(p.state(p.client), State::Established, "the connection held");
    Download { got, frames: p.link.sent - start, frames_while_closed, took }
}

fn whole(d: &Download) -> bool {
    d.got.len() == BODY && d.got.iter().enumerate().all(|(i, &b)| b == byte(i))
}

/// Segments of 1460 bytes the body needs, one way.
const SEGMENTS: usize = BODY.div_ceil(1460);

#[test]
fn a_clean_link_carries_the_body_with_no_frame_to_spare() {
    let d = download(Link::default(), usize::MAX, Duration::ZERO);
    assert!(whole(&d));
    assert!(d.frames < SEGMENTS * 3, "{} frames for {SEGMENTS} segments", d.frames);
}

#[test]
fn five_in_a_hundred_lost_and_some_reordered_still_completes() {
    for seed in [1, 7, 42] {
        let d = download(Link::lossy(50, 20, seed), usize::MAX, Duration::ZERO);
        assert!(whole(&d), "seed {seed}: {} of {BODY} bytes", d.got.len());
        assert!(d.took < Duration::from_secs(120), "seed {seed}: {:?}", d.took);
        assert!(d.frames < SEGMENTS * 5, "seed {seed}: {} frames", d.frames);
    }
}

#[test]
fn a_reader_that_stops_closes_the_window_and_the_stack_waits_quietly() {
    for seed in 1..=40 {
        let d = download(Link::lossy(50, 20, seed), 100 * 1024, Duration::from_secs(60));
        assert!(whole(&d), "seed {seed}: {} of {BODY} bytes", d.got.len());
        // A minute of closed window, past its first five seconds: a few
        // probes, backed off, not a frame a poll.
        assert!(d.frames_while_closed < 60, "seed {seed}: {} frames", d.frames_while_closed);
        // Once the reader is back, the rest comes in well under a minute.
        assert!(d.took < Duration::from_secs(120), "seed {seed}: {:?}", d.took);
    }
}
