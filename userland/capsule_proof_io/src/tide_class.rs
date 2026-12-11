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

//! The kernel classes of Tide at EL0, on aarch64, after the SME test. The
//! classes are declared from the hwcap words of the kernel in this capsule
//! start header, read by the parser of Tide (`capsule_tide/src/hwcap_words.rs`,
//! mounted below), and the best one is said. Then, where the SME unit
//! SMOPA is the architecture (tide_class/probe.rs), the SME class tiled
//! products are held bit for bit to the dot-product class on the same
//! batches: Q8_0, Q4_K and Q6_K, two tiles of rows against sixteen
//! activations, the smallest batch the SME tiles take. It sets up the
//! libc heap first, which the capsule bare `_start` leaves unset.

use alloc::vec::Vec;

use nonos_libc::slice::bytes::debug_line;
use tide_abi::CpuClass;
use tide_engine::kernels;
use tide_engine::quant::GgmlType;

mod batches;
#[path = "../../capsule_tide/src/hwcap_words.rs"]
mod hwcap_words;
mod probe;

/// The first four words of a ZA row, as "a,b,c,d,..".
fn say_row(line: &mut Vec<u8>, row: &[i32; 16]) {
    for v in &row[..4] {
        line.extend_from_slice(alloc::format!("{v},").as_bytes());
    }
    line.extend_from_slice(b"..");
}

fn name(class: CpuClass) -> &'static [u8] {
    match class {
        CpuClass::ArmSme => b"sme",
        CpuClass::Wasm128 => b"wasm128",
        CpuClass::ArmDot => b"dot",
        CpuClass::ArmNeon => b"neon",
        _ => b"other",
    }
}

pub fn run() {
    // The batches of the engine live on the heap, which this capsule bare
    // `_start` does not set up; without it every allocation fails.
    if nonos_libc::heap::init().is_err() {
        let _ = debug_line(b"[TIDE-CLASS] FAIL no heap\n");
        return;
    }
    let mut buf = [0u8; nonos_libc::ARGV_BYTES_MAX];
    let n = nonos_libc::mk_args(buf.as_mut_ptr(), buf.len());
    let Some(words) =
        usize::try_from(n).ok().and_then(|n| hwcap_words::caps(&buf[..n.min(buf.len())]))
    else {
        let _ = debug_line(b"[TIDE-CLASS] FAIL no hwcap words in the start header\n");
        return;
    };
    let (dot, sme) = hwcap_words::arm_classes(words);
    if dot {
        kernels::declare(CpuClass::ArmDot);
    }
    if sme {
        kernels::declare(CpuClass::ArmSme);
    }
    if !(dot && sme) {
        let _ = debug_line(
            b"[TIDE-CLASS] FAIL the hwcap words show no dot or no SME with int8 products\n",
        );
        return;
    }
    // The engine ranks SME below dot until hardware measures it.
    let mut line = Vec::from(&b"[TIDE-CLASS] declared dot sme, best "[..]);
    line.extend_from_slice(name(kernels::best().class));
    line.push(b'\n');
    let _ = debug_line(&line);
    if kernels::kernels(CpuClass::ArmSme).is_none() {
        let _ = debug_line(b"[TIDE-CLASS] FAIL sme declared but not available (no dot, or a streaming vector under 64 bytes)\n");
        return;
    }
    let rows = probe::rows();
    if !probe::architectural(&rows) {
        let mut line = Vec::from(&b"[TIDE-CLASS] sme against dot: waits for hardware, this unit's SMOPA is not the architecture's: row 0 "[..]);
        say_row(&mut line, &rows.0);
        line.extend_from_slice(b", row 1 ");
        say_row(&mut line, &rows.1);
        line.extend_from_slice(b"; expected row 0 all 0, row 1 all 4\n");
        let _ = debug_line(&line);
    } else if [GgmlType::Q8_0, GgmlType::Q4K, GgmlType::Q6K].into_iter().all(batches::same) {
        let _ =
            debug_line(b"[TIDE-CLASS] sme against dot: PASS, Q8_0, Q4_K and Q6_K bit-identical\n");
    } else {
        let _ = debug_line(b"[TIDE-CLASS] FAIL sme and dot differ\n");
    }
}
