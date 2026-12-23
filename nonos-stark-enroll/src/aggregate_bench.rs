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

//! `aggregate-bench <trust-dir> <count>`: one timed proof and check of the boot
//! aggregate over the first `count` capsule manifests of a trust set (0 for all
//! of them), for tools/nonos-proving-bench. The check is the kernel's: measure
//! every manifest, then verify (src/security/boot_aggregate). The line carries
//! a hash of the blob, so runs at different thread counts can be compared byte
//! for byte. Nothing is written to disk.
//!
//! `aggregate-check <trust-dir> <out-dir>`: the kernel's check alone, of the
//! aggregate.bin and aggregate.root that `aggregate` wrote, so its time and
//! peak memory are the verifier's and nothing of the prover's.

use std::path::Path;
use std::time::Instant;

use crate::aggregate::check::{measure_manifests, table};
use crate::aggregate::rule::{judge, Verdict};
use crate::aggregate::{build, manifests};

pub fn run(trust: &str, count: &str) {
    let all = manifests(Path::new(trust));
    let n = match count.parse::<usize>() {
        Ok(0) => all.len(),
        Ok(n) if n <= all.len() => n,
        _ => crate::io::die("aggregate-bench: the count is not a number of manifests in the set"),
    };
    let refs: Vec<&[u8]> = all[..n].iter().map(Vec::as_slice).collect();
    let t = Instant::now();
    let built = build(&refs).unwrap_or_else(|| crate::io::die("aggregate-bench: nothing to prove"));
    let prove = t.elapsed();
    let t = Instant::now();
    let held = measure_manifests(&refs);
    let verdict = judge(true, table(&built.blob, &built.root).as_deref(), &held);
    let verify = t.elapsed();
    let blob = blake3::hash(&built.blob);
    println!(
        "aggregate: manifests={n} prove_us={} verify_us={} bytes={} blob={}",
        prove.as_micros(),
        verify.as_micros(),
        built.blob.len(),
        crate::io::hex(&blob.as_bytes()[..8])
    );
    if verdict != (Verdict::Passed { count: n as u16 }) {
        crate::io::die("aggregate-bench: the aggregate did not pass");
    }
}

pub fn check(trust: &str, out: &str) {
    let all = manifests(Path::new(trust));
    let refs: Vec<&[u8]> = all.iter().map(Vec::as_slice).collect();
    let out = Path::new(out);
    let blob = crate::io::read(&out.join("aggregate.bin").to_string_lossy());
    let root = crate::io::read_root(&out.join("aggregate.root").to_string_lossy());
    let t = Instant::now();
    let held = measure_manifests(&refs);
    let verdict = judge(true, table(&blob, &root).as_deref(), &held);
    let us = t.elapsed().as_micros();
    let blob = crate::io::hex(&blake3::hash(&blob).as_bytes()[..8]);
    println!("check: manifests={} verify_us={us} blob={blob}", refs.len());
    if verdict != (Verdict::Passed { count: refs.len() as u16 }) {
        crate::io::die("aggregate-check: the aggregate did not pass");
    }
}
