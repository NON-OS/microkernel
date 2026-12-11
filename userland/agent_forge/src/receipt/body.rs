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

//! Link bodies as receipt_chain.toml lays them out: fields in order, no
//! padding, integers little-endian, a text a u16 length and its UTF-8.

/// The link kinds this writes.
pub const TESTS: u16 = 1;
pub const RESULTS: u16 = 6;

const MAX_TEXT: usize = 1024;
const MAX_BODY: usize = 1 << 20;
const MAX_SEALS: usize = 256;

/// Who set the tests: a task graph the user approved, or a person writing them directly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    TaskGraph = 0,
    Person = 1,
}

/// Link 1 fields.
pub struct TestsLink {
    pub origin: Origin,
    pub graph_hash: [u8; 32],
    pub prompt_hash: [u8; 32],
    pub seal_root: [u8; 32],
    pub seal_count: usize,
    pub approved_ms: u64,
}

/// One sealed test outcome: its path, whether it ran and passed, and
/// how long it took.
pub struct Ran<'a> {
    pub path: &'a str,
    pub ran: bool,
    pub passed: bool,
    pub duration_ms: u32,
}

/// Link 1 body.
pub fn tests_body(t: &TestsLink) -> Result<Vec<u8>, String> {
    let count = seals(t.seal_count)?;
    let mut b = Vec::with_capacity(107);
    b.push(t.origin as u8);
    b.extend_from_slice(&t.graph_hash);
    b.extend_from_slice(&t.prompt_hash);
    b.extend_from_slice(&t.seal_root);
    b.extend_from_slice(&count.to_le_bytes());
    b.extend_from_slice(&t.approved_ms.to_le_bytes());
    Ok(b)
}

/// Link 6 body. The outcomes are every sealed test, each once, in path
/// byte order; a test that did not run is "not run", never a pass.
pub fn results_body(
    seal_root: [u8; 32],
    elf_digest: [u8; 32],
    log_id: [u8; 16],
    seqs: (u64, u64),
    outcomes: &[Ran],
) -> Result<Vec<u8>, String> {
    let count = seals(outcomes.len())?;
    if let Some(w) = outcomes.windows(2).find(|w| w[0].path.as_bytes() >= w[1].path.as_bytes()) {
        return Err(format!(
            "{} and {} are not in path byte order, each once",
            w[0].path, w[1].path
        ));
    }
    let mut b = Vec::new();
    b.extend_from_slice(&seal_root);
    b.extend_from_slice(&elf_digest);
    b.extend_from_slice(&log_id);
    b.extend_from_slice(&seqs.0.to_le_bytes());
    b.extend_from_slice(&seqs.1.to_le_bytes());
    b.extend_from_slice(&count.to_le_bytes());
    for o in outcomes {
        text(&mut b, o.path)?;
        b.push(match (o.ran, o.passed) {
            (false, _) => 2,
            (true, true) => 1,
            (true, false) => 0,
        });
        b.extend_from_slice(&o.duration_ms.to_le_bytes());
    }
    Ok(b)
}

/// A link as it stands in the chain: its 8-byte head, then its body.
pub fn link(kind: u16, body: &[u8]) -> Result<Vec<u8>, String> {
    if body.len() > MAX_BODY {
        return Err(format!("a body of {} bytes is over the 1 MiB limit", body.len()));
    }
    let len = u32::try_from(body.len()).map_err(|e| e.to_string())?;
    let mut l = Vec::with_capacity(8 + body.len());
    l.extend_from_slice(&kind.to_le_bytes());
    l.extend_from_slice(&0u16.to_le_bytes());
    l.extend_from_slice(&len.to_le_bytes());
    l.extend_from_slice(body);
    Ok(l)
}

fn seals(n: usize) -> Result<u16, String> {
    if n > MAX_SEALS {
        return Err(format!("{n} sealed tests is over the limit of {MAX_SEALS}"));
    }
    u16::try_from(n).map_err(|e| e.to_string())
}

fn text(b: &mut Vec<u8>, s: &str) -> Result<(), String> {
    if s.len() > MAX_TEXT {
        return Err(format!("a text of {} bytes is over the limit of {MAX_TEXT}", s.len()));
    }
    let n = u16::try_from(s.len()).map_err(|e| e.to_string())?;
    b.extend_from_slice(&n.to_le_bytes());
    b.extend_from_slice(s.as_bytes());
    Ok(())
}
