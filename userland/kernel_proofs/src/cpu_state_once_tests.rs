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
//! The CPU identity, features, caches and per-CPU records were static mut,
//! read with unsafe while an AP could still be writing its own record. Each
//! is now a spin::Once, published whole; nothing in the state files is
//! static mut or reads through unsafe.

const GLOBALS: &str = include_str!("../../../src/arch/x86_64/cpu/state_globals.rs");
const GETTERS: &str = include_str!("../../../src/arch/x86_64/cpu/state_getters.rs");
const FEATURES: &str = include_str!("../../../src/arch/x86_64/cpu/state_features.rs");
const INIT: &str = include_str!("../../../src/arch/x86_64/cpu/state_init.rs");

#[test]
fn the_cpu_state_is_published_once_and_read_without_unsafe() {
    assert!(!GLOBALS.contains("pub static mut") && !GLOBALS.contains("\nstatic mut"), "no static mut");
    for (name, src) in [("getters", GETTERS), ("features", FEATURES)] {
        assert!(!src.contains("unsafe"), "{name} reads through no unsafe");
    }
    for name in ["BSP_DATA", "CPU_ID", "CPU_FEATURES", "CACHE_INFO", "TOPOLOGY"] {
        assert!(GLOBALS.contains(&format!("pub static {name}: Once<")), "{name} is a Once");
    }
    assert!(GLOBALS.contains("pub static AP_DATA: [Once<PerCpuData>; MAX_CPUS]"));
    let init: String = INIT.split_whitespace().collect();
    assert!(init.contains("AP_DATA[cpu_idasusize].call_once(||data);"), "an AP's record is published whole");
}
