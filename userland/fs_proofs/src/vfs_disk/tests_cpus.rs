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

//! The boot store read on one thread and on eight at once, over the same
//! recorded store: whether the vfs side of a request costs more when more
//! CPUs run. Each thread loads its own copy, as the disk shim is one per
//! thread, so no lock is shared but the allocator's. The figure compared is
//! the CPU time each thread spent per request (/proc/thread-self/schedstat),
//! so a host with fewer cores than threads does not read as a slower load.
//!
//! The kernel and the driver are not in it: the shim answers a read from
//! memory. It tells the vfs part apart from theirs, nothing more.
//!
//! Run by hand: cargo test --release --lib cpus -- --ignored --nocapture

use std::time::Instant;

use super::blk::load::{Load, Step};
use super::fixture::{bytes, image, install, refs, Layout};

/// The 076b store's shape, under the store's 96 MiB cap: about 2,900
/// requests, most of them 32 KiB.
fn store() -> Vec<(String, Vec<u8>)> {
    (0..88u32)
        .map(|i| (format!("/bench/f{i}"), bytes(i as u8, (1 << 20) + 37 * i as usize)))
        .collect()
}

fn cpu_ns() -> u64 {
    let stat = std::fs::read_to_string("/proc/thread-self/schedstat").expect("schedstat");
    stat.split_whitespace().next().and_then(|n| n.parse().ok()).expect("on-CPU ns")
}

/// One whole load: (requests, CPU ns this thread spent, wall ns).
fn one_load(files: &[(String, Vec<u8>)]) -> (u64, u64, u64) {
    install(&image(&refs(files), Layout::Packer));
    let (cpu, wall) = (cpu_ns(), Instant::now());
    let mut load = Load::begin().expect("a store");
    let requests = loop {
        match load.step_for(1_000_000) {
            Step::More => {}
            Step::Done(staged, refused) => {
                let got: Vec<_> = staged.iter().map(|e| e.name.clone()).collect();
                let lost: Vec<_> =
                    files.iter().map(|f| &f.0).filter(|n| !got.contains(n)).collect();
                assert_eq!((staged.len(), refused), (files.len(), 0), "lost {lost:?}");
                break load.rate().requests;
            }
            Step::Failed(e) => panic!("{e:?}"),
        }
    };
    (requests, cpu_ns() - cpu, wall.elapsed().as_nanos() as u64)
}

/// Each of `threads` loads `rounds` times; the CPU ns per request of each.
fn run(threads: usize, rounds: usize) -> Vec<f64> {
    let workers: Vec<_> = (0..threads)
        .map(|_| {
            std::thread::spawn(move || {
                let files = store();
                one_load(&files);
                let (mut req, mut cpu) = (0, 0);
                for _ in 0..rounds {
                    let (r, c, _) = one_load(&files);
                    (req, cpu) = (req + r, cpu + c);
                }
                cpu as f64 / req as f64
            })
        })
        .collect();
    workers.into_iter().map(|w| w.join().expect("a worker")).collect()
}

#[test]
#[ignore = "a measurement, run by hand"]
fn the_vfs_side_of_a_request_on_one_thread_and_on_eight() {
    let one = run(1, 5);
    let eight = run(8, 5);
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let (a, b) = (mean(&one), mean(&eight));
    println!("cores on this host: {}", std::thread::available_parallelism().map_or(0, |n| n.get()));
    println!("1 thread : {a:.0} ns of CPU a request");
    println!("8 threads: {b:.0} ns of CPU a request (each: {eight:.0?})");
    println!("8 over 1 : {:.2}x", b / a);
}
