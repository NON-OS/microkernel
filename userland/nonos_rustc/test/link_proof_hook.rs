// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hook patch 0004 adds to `rustc_codegen_ssa`, the same declaration,
//! so `link_proof.rs` runs `drive/link.rs` and lld without a rustc built.

pub mod back {
    pub mod link {
        pub static LINK_IN_PROCESS: std::sync::OnceLock<
            fn(&std::process::Command) -> std::io::Result<std::process::Output>,
        > = std::sync::OnceLock::new();
    }
}
