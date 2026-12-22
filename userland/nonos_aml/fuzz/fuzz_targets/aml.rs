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

//! A hostile DSDT or SSDT and hostile hardware behind it. The first byte
//! picks how the table arrives (wrapped in a good header with a good
//! checksum, so the fuzzer reaches the parser, or as raw bytes for the
//! header checks) and how many of the rest are AML; what follows the AML
//! answers every region read. The table loads, every space is connected so
//! each _REG runs, and every method it defined is called with integer
//! arguments. Nothing may panic; the interpreter's own budget (steps, call
//! depth, stack, allocation, time) must end every evaluation, which
//! libFuzzer's -timeout and -rss_limit_mb hold it to.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_aml::exec::{ExecLimits, Machine};
use nonos_aml::load::Aml;
use nonos_aml::namespace::Kind;
use nonos_aml::object::Object;
use nonos_aml::region::Space;

#[path = "aml_host.rs"]
mod host;
use host::{table, Hostile};

/// Methods called at most, so one input stays well inside the timeout.
const CALLS: usize = 64;

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else {
        return;
    };
    // The low bits say where the AML ends and the hardware's answers begin.
    let split = rest.len() * usize::from(mode >> 2) / 63;
    let (aml_bytes, answers) = rest.split_at(split.min(rest.len()));
    let bytes = match mode & 3 {
        0 => table(b"DSDT", aml_bytes),
        1 => table(b"SSDT", aml_bytes),
        _ => aml_bytes.to_vec(),
    };
    let mut aml = Aml::default();
    let mut host = Hostile { answers, at: 0, clock: 0 };
    let limits = ExecLimits::DEFAULT;
    if Machine::new(&mut aml, &mut host, limits).load_table(&mut aml, bytes).is_err() {
        return;
    }
    for space in 0..=0x0Au8 {
        let _ = Machine::new(&mut aml, &mut host, limits).connect(&mut aml, Space(space));
    }
    let methods: Vec<(u32, u8)> = (0..aml.ns.len() as u32)
        .filter_map(|id| match aml.ns.get(id).map(|e| &e.kind) {
            Some(Kind::Method(info)) => Some((id, info.args())),
            _ => None,
        })
        .take(CALLS)
        .collect();
    for (id, args) in methods {
        let args = (0..args).map(|i| Object::Integer(u64::from(i) * 0x1111)).collect();
        let _ = Machine::new(&mut aml, &mut host, limits).evaluate(&mut aml, id, args);
    }
});
