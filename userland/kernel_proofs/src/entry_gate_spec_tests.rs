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

//! Every Rust `extern "x86-interrupt"` gate the IDT installs runs the entry
//! speculation work when it interrupted ring 3, right after it clears AC and
//! before anything else. Without it a device IRQ, APIC LVT vector, IPI, NMI
//! or fatal gate taken from user code ran its handler on branch predictions
//! that user code had trained.

const GATES: [(&str, &str); 4] = [
    ("broker", include_str!("../../../src/arch/x86_64/interrupt/broker/isr/gate.rs")),
    ("lvt", include_str!("../../../src/arch/x86_64/interrupt/apic/lvt_gates.rs")),
    ("ipi", include_str!("../../../src/arch/interrupt_controller/ipi_dispatch/x86_64/gates.rs")),
    ("fatal", include_str!("../../../src/interrupts/isr/wrappers_fatal.rs")),
];
const NMI: &str = include_str!("../../../src/interrupts/isr/wrappers.rs");
const BOUNDARY: &str = include_str!("../../../src/security/hardening/speculation/boundary.rs");
const SPECULATION: &str = include_str!("../../../src/security/hardening/speculation/mod.rs");

const GATE: &str = "extern \"x86-interrupt\" fn ";
const CALL: &str = "crate::security::hardening::speculation::gate_entry(frame.code_segment)";

/// The first two statements of the gate body that starts at `at`, with
/// comment lines left out.
fn first_two(src: &str, at: usize) -> (String, String) {
    let body = &src[at..];
    let body = &body[body.find('{').unwrap() + 1..];
    let code: Vec<&str> = body.lines().filter(|l| !l.trim().starts_with("//")).collect();
    let code = code.join("\n");
    let mut stmts = code.split(';').map(|s| s.trim().to_string());
    (stmts.next().unwrap(), stmts.next().unwrap())
}

fn assert_gate(name: &str, src: &str, at: usize) {
    let (first, second) = first_two(src, at);
    assert!(first.ends_with("clear_ac()"), "{name}: first statement {first:?}");
    assert_eq!(second, CALL, "{name}: second statement");
}

#[test]
fn every_rust_gate_runs_gate_entry_after_clear_ac() {
    for (name, src) in GATES {
        let gates = src.matches(GATE).count();
        let calls = src.matches("gate_entry(").count();
        assert!(gates > 0 && gates == calls, "{name}: {gates} gates, {calls} gate_entry calls");
        for (at, _) in src.match_indices(GATE) {
            assert_gate(name, src, at);
        }
    }
}

#[test]
fn the_nmi_gate_runs_gate_entry_after_clear_ac() {
    let at = NMI.find("fn isr_nmi(").unwrap();
    assert_gate("nmi", NMI, at);
    assert_eq!(NMI.matches("gate_entry(").count(), 1);
}

#[test]
fn gate_entry_runs_kernel_entry_only_from_ring_3() {
    let f = &BOUNDARY[BOUNDARY.find("pub fn gate_entry(cs: u64) {").unwrap()..];
    let body = &f[..f.find("\n}\n").unwrap()];
    let check = body.find("if cs & 3 == 3 {").unwrap();
    let call = body.find("kernel_entry();").unwrap();
    assert!(check < call);
    assert_eq!(body.matches("kernel_entry").count(), 1);
    assert!(SPECULATION.contains("pub use boundary::gate_entry;"));
}
