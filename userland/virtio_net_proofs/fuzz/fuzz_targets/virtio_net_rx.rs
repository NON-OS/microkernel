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

//! take_one over whatever a device writes in the used ring: the used index,
//! the entry id and length, at any ring position, and a caller buffer
//! of any size. Every buffer byte carries a mark of its slot and offset, so
//! a frame read from anywhere but the named buffer, after the header, shows.
//! Never a panic; a frame is at most an Ethernet frame and fits the caller
//! buffer; an id past the buffers is dropped and never posted back; any
//! other entry posts its own buffer back, wiped over what the device wrote.

#![no_main]

use libfuzzer_sys::fuzz_target;
use virtio_net_proofs::constants::VQ_USED_OFFSET;
use virtio_net_proofs::constants::{MAX_ETHERNET_FRAME, RX_BUFFER_LEN, RX_DESC_COUNT};
use virtio_net_proofs::constants::{VIRTIO_NET_HDR_LEN, VIRTIO_NET_HDR_LEN_V1};
use virtio_net_proofs::fuzzing::harness::Dev;
use virtio_net_proofs::rx::take_one;

const BUF: usize = RX_BUFFER_LEN as usize;

/// Entries one input may name; more only repeat what these cover.
const ENTRIES_MAX: usize = 64;

thread_local! {
    /// The marks of every buffer, made once for the run.
    static MARKS: Vec<Vec<u8>> = (0..usize::from(RX_DESC_COUNT))
        .map(|slot| (0..BUF).map(|off| mark(slot, off)).collect())
        .collect();
    /// The memory of one queue for the whole run: every buffer is marked again
    /// once used, so each input starts from fully marked buffers. The ring
    /// is not cleared between inputs: every word take_one reads, and every
    /// avail entry checked, is written by the input before it is read.
    static DEV: Dev = {
        let dev = Dev::rx();
        (0..usize::from(RX_DESC_COUNT)).for_each(|s| label(&dev, s));
        dev
    };
}

/// Never 0, so a wiped byte shows, and never 0xFF, what a read outside the
/// window answers.
fn mark(slot: usize, off: usize) -> u8 {
    1 + ((slot * 37 + off * 11 + (off >> 8) * 3) % 254) as u8
}

fn label(dev: &Dev, slot: usize) {
    MARKS.with(|m| dev.bufs.put(slot * BUF, &m[slot]));
}

/// The frame the documented rule hands on for `used_len`, or 0.
fn expected(used_len: u32, hdr: usize, room: usize) -> usize {
    let len = (used_len as usize).saturating_sub(hdr);
    let ok = len > 0 && len <= MAX_ETHERNET_FRAME && hdr + len <= BUF && len <= room;
    if ok {
        len
    } else {
        0
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((head, entries)) = data.split_first_chunk::<3>() else { return };
    let hdr = if head[0] & 1 == 0 { VIRTIO_NET_HDR_LEN } else { VIRTIO_NET_HDR_LEN_V1 };
    let mut out = vec![0u8; usize::from(u16::from_le_bytes([head[1], head[2]])) % (BUF + 1)];
    DEV.with(|dev| run(dev, hdr, &mut out, entries));
});

fn run(dev: &Dev, hdr: usize, out: &mut [u8], entries: &[u8]) {
    let mut rx = dev.rx_queue().with_hdr_len(hdr);
    rx.prime();
    let mut held = vec![0u8; BUF];
    for e in entries.chunks_exact(12).take(ENTRIES_MAX) {
        let word = |at: usize| u32::from_le_bytes(e[at..at + 4].try_into().unwrap());
        let (id, used_len) = (word(0), word(4));
        let used_idx = u16::from_le_bytes([e[8], e[9]]);
        rx.last_used = u16::from_le_bytes([e[10], e[11]]);
        let at = VQ_USED_OFFSET + 4 + 8 * usize::from(rx.last_used % 256);
        dev.ring.put(at, &e[..8]);
        dev.ring.put(VQ_USED_OFFSET + 2, &used_idx.to_le_bytes());
        let (before, last, posted) = (out.to_vec(), rx.last_used, rx.next_avail);
        let Some(got) = take_one(&mut rx, out) else {
            assert_eq!(used_idx, last, "nothing waiting, yet no frame");
            assert_eq!((rx.last_used, rx.next_avail), (last, posted));
            assert_eq!(*out, before[..], "the caller's buffer was written");
            continue;
        };
        assert_ne!(used_idx, last, "a frame taken with nothing waiting");
        assert_eq!(rx.last_used, last.wrapping_add(1));
        assert!(got <= MAX_ETHERNET_FRAME && got <= out.len(), "frame of {got}");
        assert_eq!(out[got..], before[got..], "written past the frame");
        if id >= u32::from(RX_DESC_COUNT) {
            assert_eq!(got, 0, "an id past the buffers yields no frame");
            assert_eq!(rx.next_avail, posted, "an id past the buffers is posted back");
            continue;
        }
        let slot = id as usize;
        assert_eq!(got, expected(used_len, hdr, out.len()), "id {id} used_len {used_len}");
        let wiped = (used_len as usize).min(BUF);
        held.iter_mut().enumerate().for_each(|(i, b)| *b = dev.bufs.get(slot * BUF + i));
        MARKS.with(|m| {
            let marks = &m[slot];
            assert!(out[..got] == marks[hdr..hdr + got], "frame not from buffer {slot}");
            assert!(held[..wiped].iter().all(|&b| b == 0), "buffer {slot} not wiped");
            assert!(held[wiped..] == marks[wiped..], "buffer {slot} changed past the write");
        });
        assert_eq!(rx.next_avail, posted.wrapping_add(1), "the buffer is not posted back");
        assert_eq!(dev.avail(posted), id as u16, "posted back is not the buffer used");
        label(dev, slot);
    }
}
