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
//! `forge pack <out> --adapter <gguf> --base <gguf> --examples <jsonl>
//! --suite <benchmark> --scored <runs> --baseline <runs>`: a LoRA adapter
//! made a skill pack, with the held-out score it is offered on. With
//! `--listing <id>` and the flags of the machine (machine.rs), the claim is
//! also asserted as the SCORE Statement of the machine, in SCORE.json.

use std::fs;
use std::path::Path;

use agent_graph::hash::unhex;
use nonos_hash::sha256;

use super::args::Args;
use super::config::config;
use super::machine::keyring;
use crate::bench::{pack as write, Pack};
use crate::purse::{signed_json, Keyring, Statement, SCORE};

pub fn pack(a: &Args, out: &Path) -> Result<String, String> {
    let cfg = config(a)?;
    let p = |f: &str| a.need(f).map(Path::new);
    let report = write(&Pack {
        out,
        adapter: p("adapter")?,
        base: p("base")?,
        examples: p("examples")?,
        suite: p("suite")?,
        scored: p("scored")?,
        baseline: p("baseline")?,
        tools: &cfg.tools,
    })?;
    match (cfg.machine, a.get("listing")) {
        (Some(m), Some(listing)) => {
            let subject = unhex(listing.as_bytes()).ok_or("--listing is 64 hex digits")?;
            let claim = fs::read(out.join("CLAIM")).map_err(|e| e.to_string())?;
            let s = Statement {
                machine: m.id,
                kind: SCORE,
                subject,
                seq: 0,
                body: sha256(&claim),
                release: m.release,
                attestation: m.attestation,
            };
            let signed = keyring(a)?.sign_statement(&m, &s)?;
            let mut json = signed_json(&s, &signed, m.chain_id);
            json["format"] = "nonos.forge.score.v1".into();
            fs::write(out.join("SCORE.json"), json.to_string()).map_err(|e| e.to_string())?;
            Ok(format!("{report}score   signed by {}\n", json["signer"].as_str().unwrap_or("")))
        }
        _ => Ok(report),
    }
}
