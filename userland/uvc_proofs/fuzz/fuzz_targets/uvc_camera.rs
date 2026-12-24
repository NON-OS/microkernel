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

//! Any bytes as a camera's configuration descriptors, walked as the driver
//! walks them (`nonos_uvc/src/walk.rs`, `frames.rs`) and listed as OPEN
//! answers (`capsule_driver_uvc/src/listing.rs`). A camera taken has a
//! format, every format an index past 0, and every alternate setting past 0
//! an isochronous IN endpoint whose service interval carries what its
//! wMaxPacketSize says, no more than three 1024-byte transactions. The
//! listing fits one reply, names at most 255 formats, and reads back as the
//! camera's ids and its formats in order, each with its first 255 frames,
//! nothing past them; it stops short of every format only at 255 or when
//! the next would not fit.
//!
//! The first byte picks the bytes as they are or a configuration built
//! from them: a control and a streaming interface, then ops that add an
//! MJPEG or uncompressed format, a frame, an alternate setting, an endpoint,
//! a descriptor of any bytes, or repeat the last up to 255 times, so a
//! camera of hundreds of formats is a few bytes away.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_uvc::{camera, Camera, FormatKind};
use uvc_proofs::listing::listing;
use uvc_proofs::wire::CHUNK;

const IDS: (u16, u16) = (0x046d, 0x0825);

fn listed(cam: &Camera, out: &[u8]) {
    assert!(out.len() <= CHUNK, "a listing of {} bytes", out.len());
    assert_eq!(out[..4], [0x6d, 0x04, 0x25, 0x08]);
    let count = usize::from(out[4]);
    let mut at = 5;
    for f in &cam.formats[..count] {
        let (kind, fourcc) = match f.kind {
            FormatKind::Uncompressed { fourcc, .. } => (1, fourcc),
            FormatKind::Mjpeg => (2, [0; 4]),
        };
        assert_eq!(out[at..at + 6], [f.index, kind, fourcc[0], fourcc[1], fourcc[2], fourcc[3]]);
        let n = usize::from(out[at + 6]);
        assert_eq!(n, f.frames.len().min(255));
        at += 7;
        for fr in &f.frames[..n] {
            let mut want = vec![fr.index];
            want.extend(fr.width.to_le_bytes());
            want.extend(fr.height.to_le_bytes());
            want.extend(fr.interval.to_le_bytes());
            assert_eq!(out[at..at + 9], want[..]);
            at += 9;
        }
    }
    assert_eq!(at, out.len(), "bytes past the formats the count names");
    if let Some(next) = cam.formats.get(count) {
        let need = 7 + 9 * next.frames.len().min(255);
        assert!(count == 255 || out.len() + need > CHUNK, "format {count} left out");
    }
}

/// A configuration built from `ops`, each an op byte and its operands.
fn build(mut ops: &[u8]) -> Vec<u8> {
    let mut c = vec![9, 0x02, 0, 0, 1, 1, 0, 0x80, 50];
    c.extend([9, 0x04, 0, 0, 0, 0x0E, 0x01, 0, 0]);
    c.extend([9, 0x04, 1, 0, 0, 0x0E, 0x02, 0, 0]);
    let mut last: Vec<u8> = Vec::new();
    let take = |ops: &mut &[u8], n: usize| {
        let (a, b) = ops.split_at(n.min(ops.len()));
        *ops = b;
        let mut v = a.to_vec();
        v.resize(n, 0);
        v
    };
    while let Some((&op, rest)) = ops.split_first() {
        ops = rest;
        let d = match op % 7 {
            0 => [vec![11, 0x24, 0x06], take(&mut ops, 1), vec![0; 7]].concat(),
            1 => {
                let b = take(&mut ops, 6);
                let mut d = vec![27, 0x24, 0x04, b[0], 1];
                d.extend(&b[1..5]);
                d.resize(21, 0);
                d.extend([b[5], 0, 0, 0, 0, 0, 0]);
                d
            }
            2 => {
                let b = take(&mut ops, 10);
                let sub = if b[0] & 1 == 0 { 0x05 } else { 0x07 };
                let mut d = vec![30, 0x24, sub, b[1], 0, b[2], b[3], b[4], b[5]];
                d.resize(17, 0);
                d.extend([b[6], b[7], b[8], b[9]]);
                d.extend([0x15, 0x16, 0x05, 0, 0]);
                d.resize(30, 0);
                d
            }
            3 => [vec![9, 0x04], take(&mut ops, 2), vec![1, 0x0E, 0x02, 0, 0]].concat(),
            4 => [vec![7, 0x05], take(&mut ops, 5)].concat(),
            5 => {
                let n = usize::from(take(&mut ops, 1)[0]);
                take(&mut ops, n)
            }
            _ => {
                let times = take(&mut ops, 1)[0];
                (0..times).for_each(|_| c.extend(&last));
                continue;
            }
        };
        c.extend(&d);
        last = d;
    }
    let total = (c.len().min(usize::from(u16::MAX)) as u16).to_le_bytes();
    c[2..4].copy_from_slice(&total);
    c
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else { return };
    let raw = if mode & 1 == 0 { rest.to_vec() } else { build(rest) };
    let Some(cam) = camera(&raw) else { return };
    assert!(!cam.formats.is_empty());
    assert!(cam.formats.iter().all(|f| f.index != 0));
    for a in &cam.alts {
        assert!(a.setting != 0 && a.endpoint & 0x80 != 0);
        let (size, extra) = (u32::from(a.max_packet & 0x7ff), u32::from(a.max_packet >> 11));
        assert!(extra < 3 && size <= 1024, "wMaxPacketSize {:#x}", a.max_packet);
        assert_eq!(a.per_interval, size * (extra + 1));
    }
    listed(&cam, &listing(&cam, IDS, CHUNK));
});
