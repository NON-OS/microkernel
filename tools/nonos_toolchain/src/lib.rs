// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The packer of adr/0024: a toolchain tree read from the build host,
//! packed into one `nonos-tc/1` bundle, held to its budget.

mod budget;
mod check;
mod crc32;
mod error;
mod gpt;
mod pack;
mod records_check;
mod region;
mod sectors;
mod stick;
mod tree;

pub use budget::{budget, BUDGETS, CEILING};
pub use check::{check, check_line, Served};
pub use error::PackError;
pub use pack::{hex, pack, Packed, Part};
pub use region::{join, records, region, region_under};
pub use stick::{stick, Extent, TOOLS_TYPE};
pub use tree::{read, Leaf};
