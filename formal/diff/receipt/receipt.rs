// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify it under
// the terms of the GNU Affero General Public License as published by the Free
// Software Foundation, either version 3 of the License, or (at your option) any
// later version. See <https://www.gnu.org/licenses/>.

//! The framing and chain files of userland/nonos_receipt, unchanged, as one
//! library for main.rs, with blake3.rs standing for the hash.

#![no_std]

extern crate alloc;

#[path = "../../../userland/nonos_receipt/src/chain.rs"]
pub mod chain;
#[path = "../../../userland/nonos_receipt/src/consts.rs"]
pub mod consts;
#[path = "../../../userland/nonos_receipt/src/error.rs"]
pub mod error;
#[path = "../../../userland/nonos_receipt/src/frame.rs"]
pub mod frame;
#[path = "../../../userland/nonos_receipt/src/link.rs"]
pub mod link;
#[path = "../../../userland/nonos_receipt/src/read.rs"]
pub mod read;
