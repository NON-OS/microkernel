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
//! The engine event-log record: the bytes of the body are the fields
//! abi/event_log.toml lists, in order; the meter load and rate follow
//! the host clock; and the service logs the record of each model once a
//! window has passed.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{Handle, Op};
use tide_engine::engine::agents::AGENT_KIND;
use tide_engine::engine::events::WAVE_KIND;
use tide_engine::engine::stats::{EngineStats, Meter, KIND, SOURCE};
use tide_engine::engine::{Engine, ModelId};
use tide_engine::service::Service;
use tide_engine::CpuClass;

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

#[test]
fn body_bytes() {
    let s = EngineStats {
        load_permille: 0x0102,
        tokens_per_s_milli: 0x0304_0506,
        ctx_used: 7,
        ctx_max: 0x0800,
        mem_mib: 9,
        model: "Qwen3-32B".into(),
    };
    let mut want = vec![0x02, 0x01, 0x06, 0x05, 0x04, 0x03, 7, 0, 0, 0, 0, 8, 0, 0, 9, 0, 0, 0];
    want.extend_from_slice(&[9, 0]);
    want.extend_from_slice(b"Qwen3-32B");
    assert_eq!((KIND, SOURCE), (0x0401, 4));
    assert_eq!(s.body(), want);
    // Past the log 1024-byte text limit the name is cut before the
    // character that would cross it.
    let long = EngineStats { model: "a".repeat(1023) + "é", ..s };
    let b = long.body();
    assert_eq!((u16::from_le_bytes([b[18], b[19]]), b.len()), (1023, 20 + 1023));
}

#[test]
fn meter_follows_the_clock() {
    let m = open("qwen3");
    let e = Engine::new(
        m.cfg,
        ModelId { sha256: [0; 32], cpu_class: CpuClass::Scalar, engine_version: 1 },
    );
    let mut meter = Meter::new(1000, &e);
    meter.busy(250);
    meter.busy(500);
    let s = meter.sample(2000, &e, 3, "tiny");
    assert_eq!((s.load_permille, s.tokens_per_s_milli, s.ctx_used, s.ctx_max), (750, 0, 0, 0));
    // Busier than the window is full load, and an empty window is idle.
    meter.busy(5000);
    assert_eq!(meter.sample(3000, &e, 3, "tiny").load_permille, 1000);
    assert_eq!(meter.sample(3000, &e, 3, "tiny").load_permille, 0);
}

#[test]
fn service_logs_engine_stats() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let model = open_model(&mut svc, &mut h, kept[0].sha256);
    let (_, sess) = call(&mut svc, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
    let sess = get::<Handle>(&sess).id;
    call(&mut svc, &mut h, Op::Submit, &submit(sess, 3), &[&[1, 2, 3]]);
    let mut steps = 0;
    while svc.busy() {
        svc.step(&mut h, 8).unwrap();
        steps += 1;
    }
    // Each step runs one wave and logs it; apart from those, the clock moves
    // 300 ms a read and a step reads it twice, so a stats window closes
    // every second step, busy for half of it.
    let waves = h.events.iter().filter(|e| e.0 == WAVE_KIND).count();
    assert_eq!(waves, steps, "one wave record a wave");
    h.events.retain(|e| e.0 != WAVE_KIND && e.0 != AGENT_KIND);
    assert_eq!(h.events.len(), steps / 2);
    let n_ctx = models[0].cfg.n_ctx as u32;
    let mut made = 0u64;
    for (kind, source, b) in &h.events {
        assert_eq!((*kind, *source), (KIND, SOURCE));
        assert_eq!(u16::from_le_bytes([b[0], b[1]]), 500);
        made += u32_at(b, 2) as u64 * 1200 / 1_000_000;
        assert!(u32_at(b, 6) >= 3);
        assert_eq!((u32_at(b, 10), u32_at(b, 14)), (n_ctx, 1));
        assert_eq!(&b[18..], b"\x04\x00tiny");
    }
    assert!(made > 0 && made <= 5, "tokens logged: {made}");
}
