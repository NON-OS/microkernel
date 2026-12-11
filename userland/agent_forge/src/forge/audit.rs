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
//! A shipped run checked by someone who was handed it: its log replays to
//! `shipped`; its manifest names the graph, the seal root and the approver
//! the log holds; the tree on disk is the tree it names; the package hash is
//! recomputed from those and the head of the log before the ship; and a signed
//! receipt, when there is one, is a RECEIPT Statement of that package whose
//! signature recovers to the signer it names. Nothing is taken on its word.

use std::fs;
use std::path::Path;

use agent_graph::encode::graph_hash;
use agent_graph::event::{read_log, Event};
use agent_graph::hash::{digest as blake3, hex};
use agent_graph::parse;
use agent_graph::replay::Project;
use nonos_nox_config::{domain_words_at, BOND};
use serde_json::Value;

use super::ship::PACKAGE_CONTEXT;
use crate::cli::bytes;
use crate::purse::{address, digest, keccak, recover, Statement, RECEIPT};
use crate::tree::Tree;

fn field<const N: usize>(v: &Value, key: &str) -> Result<[u8; N], String> {
    bytes(v[key].as_str().ok_or(format!("{key} is missing"))?, key)
}

fn same<T: PartialEq>(what: &str, a: T, b: T) -> Result<(), String> {
    if a == b {
        Ok(())
    } else {
        Err(format!("{what} does not match"))
    }
}

/// What was checked, line by line, or the first thing that does not hold.
pub fn audit(run: &Path) -> Result<String, String> {
    let read = |f: &str| fs::read(run.join(f)).map_err(|e| format!("{f}: {e}"));
    let g = parse(&read("graph.txt")?).map_err(|e| format!("graph.txt: {}", e.why))?;
    let records = read_log(graph_hash(&g), &read("log.ntge")?)
        .map_err(|(s, w)| format!("record {s}: {w}"))?;
    let p = Project::replay(&g, &records).map_err(|r| format!("record {}: {}", r.seq, r.why))?;
    let (tree, package) = p.shipped.ok_or("the log does not ship")?;
    let mut out = format!("log      {} records replay to shipped\n", records.len());
    let m: Value =
        serde_json::from_slice(&read("package/MANIFEST.json")?).map_err(|e| e.to_string())?;
    same("the manifest's graph", field(&m, "graph")?, graph_hash(&g))?;
    same("the manifest's seal root", field(&m, "seal_root")?, p.seal_root)?;
    same("the manifest's approver", Some(field(&m, "approver")?), p.approver)?;
    let n = m["log_records"].as_u64().ok_or("log_records is missing")? as usize;
    let at_ship = records.get(n).map(|r| &r.event);
    same("the ship's place in the log", matches!(at_ship, Some(Event::Shipped { .. })), true)?;
    let head = n.checked_sub(1).and_then(|i| records.get(i)).map_or(p.log.head, |r| r.link());
    same("the manifest's log head", field(&m, "log_head")?, head)?;
    let on_disk = Tree::read(&run.join("package/tree")).map_err(|e| e.to_string())?.hash();
    same("the tree on disk", on_disk, tree)?;
    same("the manifest's tree", field(&m, "tree")?, tree)?;
    let approver = p.approver.unwrap_or_default();
    let ctx = [
        PACKAGE_CONTEXT,
        &graph_hash(&g),
        &p.seal_root,
        &tree,
        &approver,
        &head,
        &(n as u64).to_be_bytes(),
    ];
    same("the package hash", blake3(&ctx), package)?;
    same("the manifest's package", field(&m, "package")?, package)?;
    out.push_str(&format!("package  {}\n", String::from_utf8_lossy(&hex(&package))));
    match read("package/RECEIPT.json") {
        Ok(bytes) => out.push_str(&receipt(
            &serde_json::from_slice(&bytes).map_err(|e| e.to_string())?,
            graph_hash(&g),
            package,
        )?),
        Err(_) => out.push_str("receipt  none\n"),
    }
    Ok(out)
}

fn receipt(r: &Value, graph: [u8; 32], package: [u8; 32]) -> Result<String, String> {
    let st = &r["statement"];
    let number = |k: &str| st[k].as_u64().ok_or(format!("{k} is missing"));
    let s = Statement {
        machine: field(st, "machineId")?,
        kind: u8::try_from(number("kind")?).map_err(|e| e.to_string())?,
        subject: field(st, "subject")?,
        seq: number("seq")?,
        body: field(st, "body")?,
        release: field(st, "release")?,
        attestation: u32::try_from(number("attestation")?).map_err(|e| e.to_string())?,
    };
    same("the receipt's kind", s.kind, RECEIPT)?;
    same("the receipt's body", s.body, package)?;
    same("the receipt's subject", s.subject, graph)?;
    let chain = r["chainId"].as_u64().ok_or("chainId is missing")?;
    let separator = keccak(&domain_words_at(&BOND, chain, field(r, "bond")?));
    let d = digest(&separator, &s.struct_hash());
    same("the receipt's digest", field(r, "digest")?, d)?;
    let sig: [u8; 65] = field(r, "signature")?;
    let public = recover(&d, &sig).ok_or("the signature recovers no key")?;
    let signer: [u8; 20] = field(r, "signer")?;
    same("the receipt's signer", address(&public), signer)?;
    let who: String = signer.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("receipt  RECEIPT on chain {chain}, signed by {who}\n"))
}
