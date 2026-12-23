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

//! Extended-state init runs after the IOMMU, and nothing before it needs
//! it: only the setup choices, plain integers, are read between paging and
//! the pass, and the remapping bring-up follows; the kernel is built
//! soft-float for x86_64; the CPU feature cache is read only by the SSE and
//! AVX bring-up that init_extended_state alone calls; and the xstate record
//! and the FPU save areas are used only by threads, guests and APs, all
//! started after it. The kernel files are read whole.

use std::fs;
use std::path::{Path, PathBuf};

const INIT: &str = include_str!("../../../../src/kernel_core/init/entry/microkernel_init.rs");
const TARGET: &str = include_str!("../../../../x86_64-nonos.json");

fn flat(s: &str) -> String {
    let code = s.lines().filter(|l| !l.trim_start().starts_with("//"));
    code.collect::<String>().chars().filter(|c| !c.is_whitespace()).collect()
}

fn x86_sources() -> Vec<(String, String)> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for e in fs::read_dir(dir).expect("src/ reads") {
            let p = e.expect("an entry").path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "rs") {
                out.push(p);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src");
    let mut files = Vec::new();
    walk(&root, &mut files);
    let rel = |p: &Path| p.strip_prefix(&root).expect("under src").display().to_string();
    let other = |r: &str| r.starts_with("arch/aarch64") || r.starts_with("arch/riscv64");
    let all = files.iter().map(|p| (rel(p), fs::read_to_string(p).expect("reads")));
    all.filter(|(r, _)| !other(r)).collect()
}

/// The files naming `word`, outside the files of `home`.
fn named_outside(word: &str, home: &[&str]) -> Vec<String> {
    let at_home = |r: &str| home.iter().any(|h| r.starts_with(h));
    let srcs = x86_sources();
    let hits = srcs.into_iter().filter(|(r, t)| t.contains(word) && !at_home(r));
    hits.map(|(r, _)| r).collect()
}

#[test]
fn extended_state_follows_the_iommu_and_precedes_threads_and_aps() {
    let init = flat(INIT);
    let at = |s: &str| init.find(s).unwrap_or_else(|| panic!("{s}"));
    let paging = at("init_vm_and_protection();");
    let pass = at("#[cfg(target_arch=\"x86_64\")]crate::arch::x86_64::dma_pass::run_boot_pass();");
    let between = &init[paging + "init_vm_and_protection();".len()..pass];
    // The setup choices, read as plain integers, name the DMA posture.
    assert_eq!(between, "crate::boot::handoff::read_setup();", "the pass right after paging");
    let iommu = at("init_dma_protection();init_extended_state();");
    assert!(pass < iommu && iommu < at("init_process_runtime();"));
    assert!(iommu < at("start_secondary_cpus();"));
    assert_eq!(init.matches("init_extended_state();").count(), 1);
}

#[test]
fn the_kernel_emits_no_vector_or_float_instruction() {
    let t = flat(TARGET);
    assert!(t.contains("\"features\":\"-mmx,-sse,-sse2,") && t.contains("+soft-float\""), "{t}");
}

#[test]
fn only_the_sse_bring_up_reads_the_feature_cache() {
    let readers = named_outside("cpu::features()", &["arch/x86_64/boot/validation/"]);
    assert!(readers.is_empty(), "{readers:?}");
    let callers = named_outside("enable_sse_avx", &["arch/x86_64/boot/validation/"]);
    assert_eq!(callers, ["kernel_core/init/entry/init_extended_state.rs"]);
}

#[test]
fn the_save_areas_belong_to_threads_guests_and_aps() {
    let mut xs = named_outside("xstate::", &["arch/x86_64/cpu/xstate.rs"]);
    xs.sort();
    let want = [
        "arch/x86_64/boot/validation/sse_avx.rs",
        "kernel_core/init/entry/init_extended_state.rs",
        "process/userspace/fpu.rs",
        "smp/ap/bring_up_late.rs",
    ];
    assert_eq!(xs, want);
    let fpu = named_outside("FpuState", &["process/", "arch/x86_64/guest/"]);
    assert!(fpu.is_empty(), "{fpu:?}");
}
