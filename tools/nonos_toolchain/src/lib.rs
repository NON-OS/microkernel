// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The packer of adr/0024: a toolchain tree read from the build host,
//! packed into one `nonos-tc/1` bundle, held to its budget.

mod budget;
mod error;
mod pack;
mod region;
mod tree;

pub use budget::{budget, BUDGETS, CEILING};
pub use error::PackError;
pub use pack::{hex, pack, Packed, Part};
pub use region::{records, region, region_under};
pub use tree::{read, Leaf};
