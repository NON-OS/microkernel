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
//! Two machines give the same tokens: deterministic sessions on the tiny
//! qwen3 and qwen2 models (Q8_0, Q4_K and Q6_K weights, seeded sampling)
//! run on every kernel class this CPU has, and each request output digest
//! is pinned. The pins were taken on x86_64; the same test on aarch64 (NEON,
//! dot product, SME) and on any other x86_64 must meet them, so a machine
//! whose kernels, libm or float handling differ fails here, not in a field.
//! Each receipt names its class and is otherwise the same on every class.
//! NONOS_TIDE_CLASSES (class names, comma-separated, e.g. ArmSme) names
//! classes that must have run, so a machine bought to cover one cannot pass
//! having skipped it (tools/nonos-tide-machines).

use super::engine::{ask, drain, spec, ID};
use super::forward::open;
use tide_abi::Receipt;
use tide_engine::engine::{Engine, ModelId, Resident};
use tide_engine::forward::Ctx;
use tide_engine::kernels::Kernels;
use tide_engine::model::Resident as Whole;
use tide_engine::pool::Serial;
use tide_engine::CpuClass;

/// The requests: (seed, prompt, tokens to make).
const ASKS: [(u64, &[u32], u32); 3] =
    [(1, &[1, 2, 3, 4], 12), (2, &[60, 50, 40, 30, 20, 10], 12), (3, &[7], 16)];

/// The output digests on every machine, by model then request.
const PINNED: [(&str, [&str; 3]); 2] = [
    (
        "qwen3",
        [
            "4898be4ddcfa48d760ac78c41a35ccf7842bcf01ef7c1f7e5c9b4476ac94fcbc",
            "20c8825b2423b27aa47003dc10c828317847125c51d98a55a17ee687d126cb5a",
            "249385421d03cca13e24f57ddf9dbdd7526baf8235f80f18da70c0aa96770719",
        ],
    ),
    (
        "qwen2",
        [
            "b06eda0d9335e4006252a6ae0940c2fe3acb7a8693d514709ec045a7066b6452",
            "7ad4704eb39ae3d60f70aa74e81d832589e88c8a170b2d585cbb6c9f04520a51",
            "98f790ee3951f22e0fd44b7c95e258ec05ef746c8852ba98a1516f25f1890980",
        ],
    ),
];

fn hex(d: &[u8; 32]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// The receipt of each request, one session per request, all in one wave.
fn receipts(arch: &'static str, k: &'static Kernels) -> Vec<Receipt> {
    let m = open(arch);
    let store = Whole { file: &m.file };
    let cx = Ctx { pool: &Serial, kernels: k, store: &store, cfg: &m.cfg, refs: &m.refs };
    let mut run = Resident::new(cx);
    let mut e = Engine::new(m.cfg, ModelId { cpu_class: k.class, ..ID });
    let requests: Vec<u64> = ASKS
        .iter()
        .map(|(seed, input, n)| {
            let s = e.open_session(spec(*seed)).unwrap();
            e.submit(s, ask(input, *n)).unwrap()
        })
        .collect();
    drain(&mut e, &mut run, &requests)
}

#[test]
fn every_machine_makes_the_pinned_tokens() {
    let mut ran = Vec::new();
    for (arch, pins) in PINNED {
        let mut first: Option<Vec<Receipt>> = None;
        for class in CpuClass::ALL {
            let Some(k) = crate::cpu::table(*class) else { continue };
            ran.push(format!("{class:?}"));
            let got = receipts(arch, k);
            let digests: Vec<String> = got.iter().map(|r| hex(&r.output_sha256)).collect();
            assert_eq!(digests, pins, "{arch} on {class:?}");
            for r in &got {
                assert_eq!(r.cpu_class, *class, "the receipt names its class");
            }
            let same_but_class: Vec<Receipt> =
                got.into_iter().map(|r| Receipt { cpu_class: CpuClass::Scalar, ..r }).collect();
            match &first {
                Some(f) => assert_eq!(&same_but_class, f, "{arch} on {class:?}"),
                None => first = Some(same_but_class),
            }
        }
    }
    ran.sort();
    ran.dedup();
    println!("classes run: {}", ran.join(" "));
    let wanted = std::env::var("NONOS_TIDE_CLASSES").unwrap_or_default();
    for w in wanted.split(',').map(str::trim).filter(|w| !w.is_empty()) {
        assert!(ran.iter().any(|r| r == w), "{w} did not run here; ran {}", ran.join(" "));
    }
}
