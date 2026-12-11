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
//! A host that proves with the steps and the answer a proof sets, checks a
//! bundle by the statements set for it, and keeps what is written.

use crate::kit::{Lines, Script};
use nonos_shell::host::{Host, Mem, Proc, Proved, Standing, Statement, Verified};
use nonos_shell::session::Session;
use std::collections::HashMap;

/// The prover, its answers set by each proof.
#[derive(Default)]
pub struct Prover {
    pub base: Script,
    pub steps: Vec<(&'static str, u64)>,
    pub proved: Option<Proved>,
    pub checks: HashMap<Vec<u8>, Verified>,
    pub nonces: Vec<Option<[u8; 32]>>,
    pub written: Vec<(Vec<u8>, Vec<u8>)>,
    pub refuse_write: bool,
}

impl Host for Prover {
    fn random(&mut self, buf: &mut [u8]) -> bool {
        self.base.random(buf)
    }
    fn wall_ms(&mut self) -> Option<u64> {
        None
    }
    fn uptime_ms(&mut self) -> Option<u64> {
        None
    }
    fn mem(&mut self) -> Option<Mem> {
        None
    }
    fn procs(&mut self) -> Option<Vec<Proc>> {
        None
    }
    fn read_file(&mut self, path: &[u8], max: usize) -> Option<Vec<u8>> {
        self.base.read_file(path, max)
    }
    fn prove(&mut self, nonce: Option<[u8; 32]>, step: &mut dyn FnMut(&[u8], u64)) -> Proved {
        self.nonces.push(nonce);
        for (name, ms) in &self.steps {
            step(name.as_bytes(), *ms);
        }
        self.proved.clone().unwrap_or(Proved::Refused(b"no answer set".to_vec()))
    }
    fn verify_bundle(&mut self, bundle: &[u8]) -> Verified {
        self.checks.get(bundle).cloned().unwrap_or(Verified::Unchecked(b"unknown bundle".to_vec()))
    }
    fn write_file(&mut self, path: &[u8], bytes: &[u8]) -> bool {
        self.written.push((path.to_vec(), bytes.to_vec()));
        !self.refuse_write
    }
}

pub fn run(host: &mut dyn Host, line: &str) -> Vec<String> {
    let mut out = Lines::default();
    Session::default().run_line(line.as_bytes(), &mut out, host);
    out.text()
}

pub fn st(name: &str, standing: Standing, detail: &str) -> Statement {
    Statement { name: name.into(), standing, detail: detail.into() }
}

pub const BUNDLE: &[u8] = b"NPRF bundle bytes";

/// The three statements of a machine bundle, two proven and one reported.
pub fn sound() -> Verified {
    Verified::Checked(vec![
        st("device", Standing::Proven, "enrolled bootloader, kernel and device"),
        st("isolation", Standing::Proven, "the isolation container"),
        st("capsules", Standing::Reported, "12 membership trailers"),
    ])
}

pub fn machine(verified: Verified) -> Prover {
    let mut checks = HashMap::new();
    checks.insert(BUNDLE.to_vec(), verified);
    Prover {
        steps: vec![
            ("registry", 12),
            ("slots", 3),
            ("secret", 1),
            ("prove", 41250),
            ("verify", 880),
        ],
        proved: Some(Proved::Bundle(BUNDLE.to_vec())),
        checks,
        ..Prover::default()
    }
}

pub fn digest() -> String {
    nonos_hash::sha256(BUNDLE).iter().map(|b| format!("{b:02x}")).collect()
}
