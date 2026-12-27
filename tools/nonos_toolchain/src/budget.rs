// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The budget of each toolchain bundle and the ceiling of the region that
//! holds them (adr/0024, format, "The budget"). A name with no budget is
//! never packed for an image, so a new toolchain is a reviewed line here.

const MIB: u64 = 1 << 20;

/// Bytes the `NONOS-TOOLS` partition may take, the list included: the
/// installed partition is sized to the same constant. It holds every
/// budget at once, with a boundary of slack per bundle.
pub const CEILING: u64 = nonos_toolchain_bundle::REGION_CEILING;

/// Each toolchain an image may ship and the most bytes its bundle file
/// may take. Go is measured: 283 MB as built
/// (`userland/nonos_go/docs/tests.md`). The others are not yet; each is the
/// room its build is allowed until its first measured size replaces it.
/// The packs of java-test and r-test are measured too, 18 376 218 and
/// 28 315 687 bytes in the shared test image: data read by their runners,
/// never programs, shipped only by a development image
/// (tools/nonos_seal/test_region.py). `linux` is not a toolchain of its own
/// but the app images of the toolchain listings, laid as the mirror folder
/// names them (tools/nonos_dev_image/medium.py): 469 MB at the pins of
/// nonos-data/market/images, which a pin move may grow.
pub const BUDGETS: [(&str, u64); 13] = [
    ("erlang", 512 * MIB),
    ("go", 512 * MIB),
    ("java-test", 24 * MIB),
    ("linux", 640 * MIB),
    ("llvm", 1024 * MIB),
    ("lua", 16 * MIB),
    ("node", 256 * MIB),
    ("perl", 128 * MIB),
    ("python", 256 * MIB),
    ("r-test", 32 * MIB),
    ("ruby", 128 * MIB),
    ("rust", 2048 * MIB),
    ("zig", 512 * MIB),
];

/// The budget of the bundle `name`, or `None` for a name no image ships.
#[must_use]
pub fn budget(name: &str) -> Option<u64> {
    BUDGETS.iter().find(|(n, _)| *n == name).map(|(_, b)| *b)
}
