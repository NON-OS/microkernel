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
//! A receipt as the city shows it: its seven links in the order
//! abi/receipt_chain.toml gives them, each passed, failed or not checked
//! yet. What a row says beside its name comes from the receipt event the
//! city folded (the ELF, the admission, the receipt id) or from what a
//! receipt checker reported (link 4 extra-axiom count). A receipt is
//! sealed only when a checker passed every link: nothing else seals it.

use alloc::format;
use alloc::string::String;

use nonos_eventlog::{Admission, Receipt};

/// The links' names, as the receipt chain spec and every report write them.
pub const LINK_NAMES: [&str; 7] =
    ["tests", "source", "build", "proofs", "admission", "results", "quote"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Check {
    NotChecked,
    Passed,
    /// Failed, with the words of the checker for why.
    Failed(String),
}

/// What a receipt checker reported for one receipt: the check of each link in
/// link order, and the extra-axiom count its proofs link carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub links: [Check; 7],
    pub extra_axioms: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The number of the link, 1 to 7.
    pub link: u8,
    pub name: &'static str,
    pub check: Check,
    pub says: String,
}

/// How a program was admitted, in the words link the kinds use of 5. A local
/// build is always called that, never anything that reads as vendor.
pub fn admission_name(a: Admission) -> &'static str {
    match a {
        Admission::Vendor => "vendor",
        Admission::PathOnly => "path only",
        Admission::DeveloperRoot => "developer root",
        Admission::LocalBuild => "local build",
    }
}

/// The seven rows of `receipt`, checked as `checked` says, or every link
/// not checked when no checker has reported on it.
pub fn rows(receipt: &Receipt, checked: Option<&Checked>) -> [Row; 7] {
    core::array::from_fn(|i| Row {
        link: i as u8 + 1,
        name: LINK_NAMES[i],
        check: checked.map_or(Check::NotChecked, |c| c.links[i].clone()),
        says: says(i, receipt, checked),
    })
}

/// Whether a checker passed every link.
pub fn sealed(checked: Option<&Checked>) -> bool {
    checked.is_some_and(|c| c.links.iter().all(|l| *l == Check::Passed))
}

fn says(i: usize, r: &Receipt, checked: Option<&Checked>) -> String {
    match i {
        2 => format!("ELF {}", short(&r.elf_digest)),
        3 => checked.map_or(String::new(), |c| format!("{} extra axioms", c.extra_axioms)),
        4 => format!("kind {}: {}", r.admission as u8, admission_name(r.admission)),
        6 => format!("receipt {}", short(&r.id)),
        _ => String::new(),
    }
}

/// The first eight bytes of a digest, in hex: enough to tell two apart on
/// screen, with the whole one in the receipt.
fn short(digest: &[u8; 32]) -> String {
    digest[..8].iter().map(|b| format!("{b:02x}")).collect()
}
