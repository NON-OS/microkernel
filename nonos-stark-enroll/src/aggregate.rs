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

//! The boot aggregate of the development twin: every capsule manifest of a
//! trust set, sorted by name as the kernel build lists them
//! (build_boot_aggregate.rs), measured and proved in one format 7 STARK with
//! the kernel's own measurement code (src/security/boot_aggregate/check.rs).
//! The root is the tree of those manifests and is built into the kernel
//! beside the proof, so a boot shows the table matches the manifests it
//! carries, not that a release key vouched for them. A proof already made for
//! the same manifests, parameters and prover is kept, not made again.

use std::path::Path;

use nonos_stark_set::air::{build_aggregate, MeasuredSet};
use nonos_stark_set::attest_params::{EXTRA_BLOWUP_BITS, GRIND_BITS, LOG_ROUNDS, N_QUERIES};

#[path = "aggregate_key.rs"]
mod aggregate_key;
#[path = "../../src/security/boot_aggregate/check.rs"]
pub mod check;
#[path = "../../src/security/boot_aggregate/record.rs"]
pub mod record;
#[path = "../../src/security/boot_aggregate/rule.rs"]
pub mod rule;
#[path = "../../src/security/boot_aggregate/timed.rs"]
pub mod timed;

pub use aggregate_key::key;
#[cfg(test)]
pub use aggregate_key::{key_with, prover};

/// The epoch the table is drawn under; the kernel reads the one in the blob.
const EPOCH: u64 = 1;

pub struct Built {
    pub blob: Vec<u8>,
    pub root: [u8; 32],
}

/// Every `*.manifest.bin` under `trust/capsules`, sorted by path.
pub fn manifests(trust: &Path) -> Vec<Vec<u8>> {
    let mut paths: Vec<_> = std::fs::read_dir(trust.join("capsules"))
        .map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    paths.retain(|p| p.to_str().is_some_and(|s| s.ends_with(".manifest.bin")));
    paths.sort();
    paths
        .iter()
        .map(|p| std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display())))
        .collect()
}

/// The aggregate over `manifests` and its root, or None for an empty set or
/// one past what the blob can count.
pub fn build(manifests: &[&[u8]]) -> Option<Built> {
    let h = check::hasher();
    let set = MeasuredSet::commit(&h, manifests);
    let caps = vec![0u64; manifests.len()];
    let blob = build_aggregate(
        &h,
        LOG_ROUNDS,
        &set,
        &caps,
        EPOCH,
        N_QUERIES,
        GRIND_BITS,
        EXTRA_BLOWUP_BITS,
    )?;
    Some(Built { blob, root: check::digest_bytes(set.root()) })
}

/// `aggregate <trust-dir> <out-dir>`: aggregate.bin, aggregate.root and the
/// aggregate.key they answer for, made again only when the key changed.
pub fn run(trust: &str, out: &str) {
    let all = manifests(Path::new(trust));
    let refs: Vec<&[u8]> = all.iter().map(Vec::as_slice).collect();
    let key = crate::io::hex(&key(&refs));
    let out = Path::new(out);
    let kept = std::fs::read_to_string(out.join("aggregate.key")).is_ok_and(|k| k.trim() == key);
    if kept && out.join("aggregate.bin").is_file() && out.join("aggregate.root").is_file() {
        println!("boot aggregate: {} manifests, kept ({key})", refs.len());
        return;
    }
    let started = std::time::Instant::now();
    let built =
        build(&refs).unwrap_or_else(|| crate::io::die("boot aggregate: no manifest to prove"));
    let _ = std::fs::create_dir_all(out);
    crate::io::write(&out.join("aggregate.bin").to_string_lossy(), &built.blob);
    crate::io::write(&out.join("aggregate.root").to_string_lossy(), &built.root);
    crate::io::write(&out.join("aggregate.key").to_string_lossy(), key.as_bytes());
    let ms = started.elapsed().as_millis();
    println!(
        "boot aggregate: {} manifests, {} bytes, proved in {ms} ms",
        refs.len(),
        built.blob.len()
    );
}
