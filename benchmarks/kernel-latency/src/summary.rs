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

//! The table of a comparison run: each log is one boot (or one host run) of
//! one system, each of its latency lines one case. Per system and case: the
//! boots read, the median of their p50 and of their p90, and the range of
//! each. NONOS lines and LINUX lines parse alike, so neither side is read by
//! a rule the other is not. A FAIL line, or a case missing from a boot, is
//! counted in the table, never dropped from it.

use std::collections::BTreeMap;

/// One parsed latency line: (system, case, p50 ns, p90 ns, clock), or the
/// case and its failure.
pub enum Parsed {
    Figure { system: String, what: String, p50: u64, p90: u64, clock: String },
    Fail { system: String, what: String },
}

pub fn parse(line: &str) -> Option<Parsed> {
    let (system, rest) = line.trim_end().split_once(" latency ")?;
    // A system is one word; a kernel log line the guest prints is never a case.
    if system.contains(' ') {
        return None;
    }
    let (what, figures) = rest.split_once(": ")?;
    let (system, what) = (system.to_string(), what.to_string());
    if figures.starts_with("FAIL") {
        return Some(Parsed::Fail { system, what });
    }
    let mut f = figures.split(' ').filter_map(|kv| kv.split_once('='));
    let mut next = |key: &str| f.next().filter(|(k, _)| *k == key).map(|(_, v)| v.to_string());
    let (p50, p90) = (next("p50")?.parse().ok()?, next("p90")?.parse().ok()?);
    let (_n, clock) = (next("n")?, next("clock")?);
    Some(Parsed::Figure { system, what, p50, p90, clock })
}

#[derive(Default)]
struct Row {
    p50: Vec<u64>,
    p90: Vec<u64>,
    clocks: Vec<String>,
}

fn mid(v: &mut [u64]) -> String {
    let (m, _) = crate::stats::spread(v);
    format!("{m} ({}-{})", v[0], v[v.len() - 1])
}

/// The markdown table for `logs`, each a (label, text of one boot).
pub fn table(logs: &[(String, String)]) -> String {
    let mut rows: BTreeMap<(String, String), Row> = BTreeMap::new();
    let mut boots: BTreeMap<&str, usize> = BTreeMap::new();
    for (label, text) in logs {
        *boots.entry(label).or_default() += 1;
        for p in text.lines().filter_map(parse) {
            let what = match &p {
                Parsed::Figure { what, .. } | Parsed::Fail { what, .. } => what.clone(),
            };
            let row = rows.entry((label.clone(), what)).or_default();
            match p {
                Parsed::Figure { p50, p90, clock, .. } => {
                    row.p50.push(p50);
                    row.p90.push(p90);
                    if !row.clocks.contains(&clock) {
                        row.clocks.push(clock);
                    }
                }
                // The row exists, so a case that failed on every boot still shows.
                Parsed::Fail { .. } => {}
            }
        }
    }
    let mut out = String::from(
        "| System | Case | Boots | p50 ns, median (range) | p90 ns, median (range) | Failed or missing | Clock |\n\
         |---|---|---|---|---|---|---|\n",
    );
    for ((label, what), mut r) in rows {
        let read = boots[label.as_str()];
        let lost = read.saturating_sub(r.p50.len());
        let (p50, p90) = match r.p50.len() {
            0 => ("none".into(), "none".into()),
            _ => (mid(&mut r.p50), mid(&mut r.p90)),
        };
        let clock = r.clocks.join(", ");
        out += &format!("| {label} | {what} | {read} | {p50} | {p90} | {lost} | {clock} |\n");
    }
    out
}
