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
//! A skill pack: a LoRA adapter, the examples it was trained on, and the
//! score claim it is offered on, a held-out run of the benchmark with the
//! adapter beside one without it. Each project is graded again here, in
//! the box, from its shipped package. The hash of the pack is the SHA-256 of
//! its MANIFEST, and the claim of its CLAIM; they are the `contentHash`
//! and `claimHash` of a SKILL_PACK listing (abi/NOX_WORK_V1.md, section 7),
//! laid out in abi/skill_pack.md.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use agent_graph::hash::hex;
use nonos_hash::{sha256, Sha256};

use super::grade::grade;
use super::suite::projects;
use crate::cli::{replay, seal_root_of};

pub struct Pack<'a> {
    pub out: &'a Path,
    pub adapter: &'a Path,
    pub base: &'a Path,
    pub examples: &'a Path,
    pub suite: &'a Path,
    /// The held-out runs with the adapter, and the same projects without it.
    pub scored: &'a Path,
    pub baseline: &'a Path,
    pub tools: &'a [PathBuf],
}

/// Writes the pack to `p.out` and returns its MANIFEST and CLAIM.
pub fn pack(p: &Pack) -> Result<String, String> {
    let err = |e: io::Error| e.to_string();
    let held: Vec<_> =
        projects(p.suite)?.into_iter().filter(|b| p.scored.join(&b.name).is_dir()).collect();
    if held.is_empty() {
        return Err(format!("{} holds no run of the benchmark", p.scored.display()));
    }
    let (adapter, base) = (file_hash(p.adapter).map_err(err)?, file_hash(p.base).map_err(err)?);
    let mut lines = String::new();
    let (mut score, mut baseline) = (0, 0);
    for b in &held {
        let root = hx(&seal_root_of(&b.seals));
        let with = passed(&p.scored.join(&b.name), &b.seals, p.tools)?;
        let without = passed(&p.baseline.join(&b.name), &b.seals, p.tools)?;
        (score, baseline) = (score + usize::from(with), baseline + usize::from(without));
        lines.push_str(&format!("{} {root} {} {}\n", b.name, u8::from(with), u8::from(without)));
    }
    let bench: String =
        held.iter().map(|b| format!("{} {}\n", b.name, hx(&seal_root_of(&b.seals)))).collect();
    let claim = format!(
        "nonos-score 1\nbenchmark {}\nprojects {}\nbase {}\nadapter {}\nscore {score}\nbaseline {baseline}\n{lines}",
        hx(&sha256(bench.as_bytes())), held.len(), hx(&base), hx(&adapter)
    );
    let examples = fs::read(p.examples).map_err(err)?;
    let count = examples.split(|b| *b == b'\n').filter(|l| !l.is_empty()).count();
    let name =
        |f: &Path| f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let manifest = format!(
        "nonos-skillpack 1\nadapter adapter.gguf {}\nbase {} {}\nexamples examples.jsonl {} {count}\nclaim CLAIM {}\n",
        hx(&adapter), name(p.base), hx(&base), hx(&sha256(&examples)), hx(&sha256(claim.as_bytes()))
    );
    fs::create_dir_all(p.out).map_err(err)?;
    fs::copy(p.adapter, p.out.join("adapter.gguf")).map_err(err)?;
    fs::write(p.out.join("examples.jsonl"), &examples).map_err(err)?;
    fs::write(p.out.join("CLAIM"), &claim).map_err(err)?;
    fs::write(p.out.join("MANIFEST"), &manifest).map_err(err)?;
    let hashes = format!(
        "package {}\nclaim   {}\n",
        hx(&sha256(manifest.as_bytes())),
        hx(&sha256(claim.as_bytes()))
    );
    Ok(format!("{manifest}\n{claim}\n{hashes}"))
}

/// Shipped, by a log that replays, and every sealed test passing on its
/// package laid out afresh.
fn passed(run: &Path, seals: &[(String, String)], tools: &[PathBuf]) -> Result<bool, String> {
    let shipped = replay(run, false).is_ok_and(|r| r.contains("status Shipped"));
    Ok(shipped && grade(run, seals, tools)?.0 == seals.len())
}

fn file_hash(path: &Path) -> io::Result<[u8; 32]> {
    let (mut f, mut h, mut buf) = (File::open(path)?, Sha256::new(), vec![0u8; 1 << 20]);
    loop {
        match f.read(&mut buf)? {
            0 => return Ok(h.finalize()),
            n => h.update(&buf[..n]),
        }
    }
}

fn hx(h: &[u8; 32]) -> String {
    String::from_utf8_lossy(&hex(h)).into_owned()
}
