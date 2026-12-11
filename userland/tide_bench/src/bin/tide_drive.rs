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
//! What the drive under a model file reads (row B-7): the file read once
//! with O_DIRECT, past the page cache, in SPAN-byte reads with DEPTH
//! threads each taking the next span, timed whole; and the block device and
//! its model as sysfs names them, for its rated sequential read. The Tide
//! rate is the read rate `tide-run MODEL ... streamed` prints; B-7 asks it
//! to be at least 90% of the rated one.
//!
//!     cargo run --release --manifest-path userland/tide_bench/Cargo.toml \
//!       --bin tide-drive -- MODEL [DEPTH]

use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;
use tide_bench::direct::{open, ALIGN};

const SPAN: u64 = 8 << 20;

/// The block device holding `path` and its model, as sysfs says.
fn drive(path: &Path) -> String {
    let Ok(meta) = std::fs::metadata(path) else { return "unknown".into() };
    // Linux dev_t: the major in bits 8 to 19 and 32 up, the minor in the rest.
    let d = meta.dev();
    let (major, minor) =
        (((d >> 8) & 0xfff) | ((d >> 32) & !0xfff), (d & 0xff) | ((d >> 12) & !0xff));
    let dev = format!("/sys/dev/block/{major}:{minor}");
    let read = |p: &str| std::fs::read_to_string(p).ok().map(|s| s.trim().to_string());
    let model =
        read(&format!("{dev}/device/model")).or_else(|| read(&format!("{dev}/../device/model")));
    let name = std::fs::canonicalize(&dev)
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()));
    format!(
        "{} ({})",
        name.unwrap_or_else(|| format!("{major}:{minor}")),
        model.unwrap_or_else(|| "model not named".into())
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let Some(path) = args.get(1).map(Path::new) else {
        eprintln!("usage: tide-drive MODEL [DEPTH]");
        std::process::exit(2);
    };
    let depth: usize = args.get(2).and_then(|d| d.parse().ok()).filter(|&d| d > 0).unwrap_or(8);
    let file = open(path, true).unwrap_or_else(|e| {
        eprintln!("tide-drive: {}: {e}", path.display());
        std::process::exit(1);
    });
    let len = file.metadata().map(|m| m.len()).unwrap_or(0) / ALIGN * ALIGN;
    let next = AtomicU64::new(0);
    let start = Instant::now();
    let read: u64 = std::thread::scope(|s| {
        let workers: Vec<_> = (0..depth)
            .map(|_| {
                s.spawn(|| {
                    let mut raw = vec![0u8; (SPAN + ALIGN) as usize];
                    let at = raw.as_ptr().align_offset(ALIGN as usize);
                    let buf = &mut raw[at..at + SPAN as usize];
                    let mut got = 0u64;
                    loop {
                        let off = next.fetch_add(SPAN, Ordering::Relaxed);
                        if off >= len {
                            return got;
                        }
                        let want = SPAN.min(len - off) as usize;
                        match file.read_at(&mut buf[..want], off) {
                            Ok(n) => got += n as u64,
                            Err(e) => {
                                eprintln!("tide-drive: read at {off}: {e}");
                                std::process::exit(1);
                            }
                        }
                    }
                })
            })
            .collect();
        workers.into_iter().map(|w| w.join().unwrap_or(0)).sum()
    });
    let secs = start.elapsed().as_secs_f64();
    println!("tide-drive: {} on {}", path.display(), drive(path));
    println!(
        "read {} MiB with O_DIRECT, {} MiB spans, depth {depth}: {:.2} s, {:.2} GB/s",
        read >> 20,
        SPAN >> 20,
        secs,
        read as f64 / secs / 1e9
    );
}
