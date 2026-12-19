// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The files rustc-test carries: the pack of tools/nonos_rustc/pack.py,
//! gzipped so the toolchain it holds fits the image, inflated as it is
//! written out (unpack.rs). The gzip stream checks its sum at its end,
//! which unpack reads to. No program is carried, so the pack holds no mode.

use std::path::Path;

use flate2::read::GzDecoder;

static PACK: &[u8] = include_bytes!(env!("RUSTC_TEST_PACK"));

/// The carried files written under `work`; returns how many were written.
pub fn unpack(work: &Path) -> Result<usize, String> {
    crate::unpack::unpack(GzDecoder::new(PACK), work)
}
