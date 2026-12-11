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

//! What a run leaves: a verified example for each merged task, and when
//! every task merged, the package of the green tree with the hashes that
//! name what it was built against, and its signed receipt.

use std::fs;

use agent_graph::encode::graph_hash;
use agent_graph::event::Event;
use agent_graph::hash::{digest, file, hex};
use agent_graph::PROJECT;
use nonos_hash::sha256;
use serde_json::json;

use super::error::ForgeError;
use super::links::links;
use super::receipt::receipt;
use super::steps::Work;
use crate::engine::{Engine, Message};
use crate::nevl::Body;

pub const PACKAGE_CONTEXT: &[u8] = b"NONOS.forge.package.v1";
const BUILD_DONE: u16 = 0x0501;

fn h(hash: &[u8; 32]) -> String {
    String::from_utf8_lossy(&hex(hash)).into_owned()
}

/// Keeps the coder conversation of a merged attempt as a training example
/// and records its hash.
pub fn example<E: Engine>(
    w: &mut Work<E>,
    i: u16,
    n: u16,
    asked: &[Message],
    answer: &str,
) -> Result<(), ForgeError> {
    let mut messages: Vec<_> =
        asked.iter().map(|m| json!({"role": m.speaker.word(), "content": m.text})).collect();
    messages.push(json!({"role": "assistant", "content": answer}));
    let bytes = json!({"messages": messages}).to_string().into_bytes();
    let hash = file(&bytes);
    let dir = w.dir.join("examples");
    fs::create_dir_all(&dir)?;
    fs::write(dir.join(format!("{}.json", h(&hash))), &bytes)?;
    w.rec.emit(i, n, Event::Example { hash })
}

/// Packages the green tree and records the ship. The package hash binds
/// the graph, the sealed tests' root, the tree, the approver and the log
/// head before the ship, so it names exactly the run that produced it.
pub fn ship<E: Engine>(w: &mut Work<E>) -> Result<[u8; 32], ForgeError> {
    let p = w.rec.project();
    let (graph, root, tree) = (graph_hash(w.graph), p.seal_root, w.green.hash());
    let approver = p.approver.unwrap_or_default();
    // The log up to the ship: the package names the very run that made it.
    let (head, records) = (p.log.head, p.log.next);
    let package =
        digest(&[PACKAGE_CONTEXT, &graph, &root, &tree, &approver, &head, &records.to_be_bytes()]);
    let dir = w.dir.join("package");
    w.green.write(&dir.join("tree"))?;
    let manifest = json!({
        "format": "nonos.forge.package.v1",
        "graph": h(&graph),
        "seal_root": h(&root),
        "tree": h(&tree),
        "approver": h(&approver),
        "log_head": h(&head),
        "log_records": records,
        "package": h(&package),
    });
    let manifest = manifest.to_string();
    fs::write(dir.join("MANIFEST.json"), &manifest)?;
    receipt(w, graph, package)?;
    w.rec.emit(PROJECT, 0, Event::Shipped { tree, package })?;
    links(w, graph, tree)?;
    // NEVL names an artifact and a receipt by their SHA-256: the manifest,
    // which names the package, and the NTGE log, which is the receipt of the run.
    let receipt = sha256(&fs::read(w.dir.join("log.ntge"))?);
    let took = w.rec.nevl().elapsed_ms();
    let name = String::from_utf8_lossy(&w.graph.project).into_owned();
    let body = Body::default().u32(u32::MAX).flag(true).u32(took);
    let body = body.bytes(&sha256(manifest.as_bytes())).bytes(&receipt).text(&name);
    w.rec.nevl().append(BUILD_DONE, &body.0)?;
    Ok(package)
}
