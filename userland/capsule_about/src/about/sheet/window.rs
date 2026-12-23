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

//! This window as the kernel recorded it: how it was admitted and what it
//! may do. The word is the one in the process table, never the one the build
//! asked for, and a bit beyond what the build asked for is a problem.

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::Kind::{Pass, Problem, Text, Value};
use super::{row, words, Group, Row, Sheet};
use crate::about::data::admission::{badge, Admission};
use crate::about::data::caps::{granted, ALL_CAPS};
use crate::about::data::own_caps::{MASK, OPTIONAL};
use crate::about::data::trust;

const NOTE: &str =
    "This program reads the proofs. What it may do is on record like that of any other.";

pub fn window(admission: Admission, held: Option<u64>) -> Sheet {
    let mut groups = vec![Group { caption: "", rows: admitted(admission) }];
    groups.push(Group { caption: "What it may do", rows: held.map_or_else(unread, may) });
    groups.push(Group { caption: "How a release signs a program", rows: signing() });
    Sheet { title: "This window", note: NOTE.into(), groups, text: "" }
}

fn admitted(a: Admission) -> Vec<Row> {
    let (word, pass, why) = badge(a);
    let kind = match a {
        _ if pass => Pass,
        Admission::Missing => Problem,
        _ => Text,
    };
    vec![row("Admission", words(word), kind), row("Why", words(why), Text)]
}

fn unread() -> Vec<Row> {
    vec![row("Capabilities", "Not readable", Text)]
}

fn may(mask: u64) -> Vec<Row> {
    let held = ALL_CAPS.iter().filter(|c| mask & c.bit != 0);
    let mut rows: Vec<Row> =
        held.map(|c| capability(c.name, c.role, (MASK | OPTIONAL) & c.bit != 0)).collect();
    let named = ALL_CAPS.iter().fold(0, |m, c| m | c.bit);
    let more = (mask & !named).count_ones();
    if more != 0 {
        rows.push(row("Not named here", format!("{more} more"), Problem));
    }
    let not = ALL_CAPS.len() as u64 - granted(mask);
    rows.push(row("Not granted", format!("{not} of {}", ALL_CAPS.len()), Text));
    rows.push(row("Capability word", format!("{mask:#x}"), Value));
    rows
}

fn capability(name: &[u8], role: &[u8], asked: bool) -> Row {
    if asked {
        return row(words(name), words(role), Text);
    }
    row(words(name), String::from("Held, and never asked for"), Problem)
}

fn signing() -> Vec<Row> {
    vec![
        row("Signatures", words(trust::HYBRID_SCHEME), Text),
        row("Chain", words(trust::SIGNING_CHAIN), Text),
        row("Manifest", words(trust::MANIFEST_FORMAT), Text),
        row("Certificate", words(trust::CERT_FORMAT), Text),
    ]
}
