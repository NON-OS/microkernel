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

//! The table the boot aggregate is checked against (src/security/boot_aggregate):
//! every capsule manifest of the trust set, sorted by name, which is the order
//! the builder proves them in (nonos-stark-enroll aggregate), and the
//! aggregate and its root from NONOS_BOOT_AGGREGATE_DIR. When that directory
//! is named, its aggregate and root must be there and well formed, or the
//! build stops; without it the kernel is built carrying none and refuses to
//! boot (src/security/boot_aggregate). A capsule-blobs kernel stages nothing:
//! its capsule pieces are linked after this compile.

use std::env;
use std::fmt::Write as _;
use std::path::Path;

pub(crate) fn stage(trust: &Path) {
    if env::var_os("CARGO_FEATURE_NONOS_BOOT_AGGREGATE").is_none()
        || env::var_os("CARGO_FEATURE_NONOS_CAPSULE_BLOBS").is_some()
    {
        return;
    }
    let capsules = trust.join("capsules");
    println!("cargo:rerun-if-changed={}", capsules.display());
    println!("cargo:rerun-if-env-changed=NONOS_BOOT_AGGREGATE_DIR");
    let mut manifests: Vec<_> = std::fs::read_dir(&capsules)
        .map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    manifests.retain(|p| p.to_str().is_some_and(|s| s.ends_with(".manifest.bin")));
    manifests.sort();
    let mut out = String::from("pub(super) const MANIFESTS: &[&[u8]] = &[\n");
    for m in &manifests {
        let _ = writeln!(out, "    include_bytes!({:?}),", m.display().to_string());
    }
    out.push_str("];\n");
    match env::var_os("NONOS_BOOT_AGGREGATE_DIR") {
        Some(dir) => {
            let (blob, root) = named(Path::new(&dir));
            println!("cargo:rerun-if-changed={}", blob.display());
            let _ = writeln!(
                out,
                "pub(super) const AGGREGATE: Option<&[u8]> = Some(include_bytes!({:?}));",
                blob.display().to_string()
            );
            let _ = writeln!(out, "pub(super) const ROOT: Option<[u8; 32]> = Some({root:?});");
        }
        None => {
            out.push_str("pub(super) const AGGREGATE: Option<&[u8]> = None;\n");
            out.push_str("pub(super) const ROOT: Option<[u8; 32]> = None;\n");
        }
    }
    let path = Path::new(&env::var("OUT_DIR").unwrap()).join("boot_aggregate_set.rs");
    std::fs::write(&path, out).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

/// The aggregate and root in `dir`, or a stop naming what is wrong: a blob
/// that is absent or does not open with the aggregate magic and a header, or
/// a root that is not 32 bytes of four field words. The kernel verifies the
/// rest; this keeps a build from shipping a check that can only refuse.
pub(crate) fn named(dir: &Path) -> (std::path::PathBuf, [u8; 32]) {
    const P: u64 = 0xFFFF_FFFF_0000_0001;
    let blob = dir.join("aggregate.bin");
    let bytes = std::fs::read(&blob).unwrap_or_else(|e| panic!("{}: {e}", blob.display()));
    if bytes.len() < 19 || !bytes.starts_with(b"NZKAGGR") {
        panic!("{}: not a boot aggregate", blob.display());
    }
    let path = dir.join("aggregate.root");
    println!("cargo:rerun-if-changed={}", path.display());
    let root: [u8; 32] = std::fs::read(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .try_into()
        .unwrap_or_else(|_| panic!("{}: a root is 32 bytes", path.display()));
    for lane in root.chunks(8) {
        if u64::from_le_bytes(lane.try_into().unwrap()) >= P {
            panic!("{}: a lane is not a field word", path.display());
        }
    }
    (blob, root)
}
