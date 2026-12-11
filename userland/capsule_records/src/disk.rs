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

//! The storage figures, on the data volume of the machine through the kernel
//! data calls (MkDataFeed, MkDataRead), the only path that holds a 256 MiB
//! file: vfs keeps every file in its own heap and refuses one past 64 MiB
//! (MAX_FILE_BYTES). A file is written whole, read back in order, read at
//! 2 000 random 4 KiB blocks, and removed.

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use nonos_hash::Sha256;
use nonos_libc::data::{mk_data_feed, mk_data_feed_begin, mk_data_feed_end, mk_data_remove};
use nonos_libc::mk_data_read;

use crate::io::{self, Clock};
use crate::stats::{block_at, next_random, MIB, US};

const FILE_NAME: &[u8] = b"/records-probe.bin";
const FILE: u64 = 256 * MIB;
/// The most one MkDataFeed seals, and one MkDataRead returns.
const FEED: usize = 1 << 20;
const READ: usize = 4 << 20;
const BLOCK: usize = 4096;
const READS: usize = 2_000;
const FIGURES: [&str; 3] = ["storage_seq_write", "storage_seq_read", "storage_rand_read_4k"];

pub fn run(clock: Clock) {
    let mut chunk = vec![0u8; FEED];
    let mut r = clock.now();
    for b in chunk.iter_mut() {
        r = next_random(r);
        *b = r as u8;
    }
    // The volume keeps a streamed file only when its SHA-256 matches the one
    // named first, so the digest is taken before the clock starts.
    let mut digest = Sha256::new();
    for _ in 0..FILE / FEED as u64 {
        digest.update(&chunk);
    }
    let digest = digest.finalize();
    // A run cut short leaves its file, and a new stream may not overwrite one.
    let _ = mk_data_remove(FILE_NAME);
    if let Err(why) = write(&chunk, &digest, clock) {
        return FIGURES.iter().for_each(|f| io::skipped(f, &why));
    }
    if let Err(why) = read_all(clock) {
        io::skipped(FIGURES[1], &why);
    }
    match random(clock, r) {
        Ok(mut samples) => io::spread(FIGURES[2], "us", US, clock, &mut samples),
        Err(why) => io::skipped(FIGURES[2], &why),
    }
    let _ = mk_data_remove(FILE_NAME);
}

fn write(chunk: &[u8], digest: &[u8; 32], clock: Clock) -> Result<(), alloc::string::String> {
    let t0 = clock.now();
    let at = mk_data_feed_begin(FILE_NAME, digest, FILE, false);
    if at != 0 {
        return Err(format!("the data volume refused the stream, {at}"));
    }
    for _ in 0..FILE / FEED as u64 {
        let rc = mk_data_feed(chunk);
        if rc < 0 {
            let _ = mk_data_feed_end(false);
            return Err(format!("the data volume refused a write, {rc}"));
        }
    }
    let end = mk_data_feed_end(false);
    if end != FILE as i64 {
        return Err(format!("the data volume did not keep the file, {end}"));
    }
    io::rate(FIGURES[0], clock, FILE, clock.now() - t0);
    Ok(())
}

fn read_all(clock: Clock) -> Result<(), alloc::string::String> {
    let mut buf = vec![0u8; READ];
    let (t0, mut at) = (clock.now(), 0u64);
    while at < FILE {
        let n = mk_data_read(FILE_NAME, at, &mut buf);
        if n <= 0 {
            return Err(format!("a read at {at} answered {n}"));
        }
        at += n as u64;
    }
    io::rate(FIGURES[1], clock, at, clock.now() - t0);
    Ok(())
}

fn random(clock: Clock, mut r: u64) -> Result<Vec<u64>, alloc::string::String> {
    let mut block = vec![0u8; BLOCK];
    let mut samples = Vec::with_capacity(READS);
    for _ in 0..READS {
        r = next_random(r);
        let at = block_at(r, FILE, BLOCK as u64);
        let t0 = clock.now();
        let n = mk_data_read(FILE_NAME, at, &mut block);
        samples.push(clock.now() - t0);
        if n != BLOCK as i64 {
            return Err(format!("a 4 KiB read at {at} answered {n}"));
        }
    }
    Ok(samples)
}
