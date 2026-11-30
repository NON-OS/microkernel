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

use super::{spawn_plan, supervisor::init_loop};
use crate::sys::boot_log;

pub fn run_init() -> ! {
    boot_log::ok("INIT", "Starting");
    super::app_choice::apply_profile();
    run_user_entry_proof();
    super::injected::attest_refusal();
    run_std_proof();
    run_spawn_proof();
    run_ripgrep();
    run_sd();
    spawn_plan::spawn_ramfs();
    spawn_plan::spawn_core_after_ramfs();
    spawn_plan::spawn_display_core();
    spawn_plan::spawn_drivers();
    spawn_plan::spawn_vfs();
    spawn_plan::spawn_network();
    spawn_plan::spawn_desktop();
    spawn_plan::spawn_market();
    spawn_plan::spawn_apps();
    run_shield();
    run_shield_vectors();
    run_recon_probe();
    run_tokio_smoke();
    // Last, so every service it attacks is already up and owns its name.
    #[cfg(feature = "nonos-capsule-attack")]
    crate::userspace::capsule_attack::run();
    super::spawn_report::report();
    super::dev_attest::dump();
    super::injected::panic();
    super::injected::fault();
    run_tool_selftest();
    lower_init_priority();
    yield_after_spawns();
    launch_final_payload();
    init_loop()
}

// proof_io's proof is a serial line, and its third step needs Debug, which
// only a kernel built with capsule-serial-debug grants: without it the step
// is refused and the capsule exits 3, a false failure. So it runs only in an
// image that can print its line (kernel_proofs proof_io_spawn).
#[cfg(all(feature = "nonos-user-entry-proof", feature = "capsule-serial-debug"))]
fn run_user_entry_proof() {
    let _ = crate::userspace::capsule_proof_io::spawn_proof_io_capsule();
}

#[cfg(not(all(feature = "nonos-user-entry-proof", feature = "capsule-serial-debug")))]
fn run_user_entry_proof() {}

#[cfg(feature = "nonos-capsule-std-proof")]
fn run_std_proof() {
    match crate::userspace::capsule_std_proof::spawn_std_proof_capsule() {
        Ok(()) => boot_log::ok("STD-PROOF", "capsule spawned"),
        Err(_) => boot_log::error("STD-PROOF capsule spawn failed"),
    }
}

#[cfg(not(feature = "nonos-capsule-std-proof"))]
fn run_std_proof() {}

#[cfg(feature = "nonos-capsule-spawn-proof")]
fn run_spawn_proof() {
    match crate::userspace::capsule_spawn_proof::spawn_spawn_proof_capsule() {
        Ok(()) => boot_log::ok("SPAWN-PROOF", "capsule spawned"),
        Err(_) => boot_log::error("SPAWN-PROOF capsule spawn failed"),
    }
}

#[cfg(not(feature = "nonos-capsule-spawn-proof"))]
fn run_spawn_proof() {}

/* The shield service starts after the network it reads over, and waits for
 * the wallet window. */
#[cfg(feature = "nonos-capsule-shield")]
fn run_shield() {
    use crate::userspace::capsule_shield as c;
    super::capsule_boot::boot("SHIELD", "shield", c::spawn_shield_capsule, c::shared_state);
}

#[cfg(not(feature = "nonos-capsule-shield"))]
fn run_shield() {}

/* Test 5, development images only: four proofs on every core, after the
 * rest of the system is up. */
#[cfg(feature = "nonos-capsule-shield-vectors")]
fn run_shield_vectors() {
    match crate::userspace::capsule_shield_vectors::spawn_shield_vectors_capsule() {
        Ok(()) => boot_log::ok("SHIELD-VECTORS", "capsule spawned"),
        Err(_) => boot_log::error("SHIELD-VECTORS capsule spawn failed"),
    }
}

#[cfg(not(feature = "nonos-capsule-shield-vectors"))]
fn run_shield_vectors() {}

/* A test image's lab run of the recon probe, after vfs and the network are
 * up: it reads the seeded scope through vfs and probes the lab server over
 * net.sockets. A standard image runs it only from the terminal. */
#[cfg(feature = "nonos-recon-probe-lab")]
fn run_recon_probe() {
    match crate::userspace::capsule_recon_probe::run_lab() {
        Ok(()) => boot_log::ok("RECON-PROBE", "lab run spawned"),
        Err(_) => boot_log::error("RECON-PROBE lab run spawn failed"),
    }
}

#[cfg(not(feature = "nonos-recon-probe-lab"))]
fn run_recon_probe() {}

#[cfg(feature = "nonos-capsule-ripgrep")]
fn run_ripgrep() {
    match crate::userspace::capsule_ripgrep::spawn_ripgrep_capsule() {
        Ok(()) => boot_log::ok("RIPGREP", "capsule spawned"),
        Err(_) => boot_log::error("RIPGREP capsule spawn failed"),
    }
}

#[cfg(not(feature = "nonos-capsule-ripgrep"))]
fn run_ripgrep() {}

#[cfg(feature = "nonos-capsule-sd")]
fn run_sd() {
    match crate::userspace::capsule_sd::spawn_sd_capsule() {
        Ok(()) => boot_log::ok("SD", "capsule spawned"),
        Err(_) => boot_log::error("SD capsule spawn failed"),
    }
}

#[cfg(not(feature = "nonos-capsule-sd"))]
fn run_sd() {}

// Boot self-test: run each installed tool once with an argument that prints and
// exits without reading stdin (`--version`, or `-h` for the getopts tool). The
// tool is spawned parented to init, so its stdout flows through the debug sink
// onto the serial log, proving the whole run path end to end. A marker frames
// each tool's output so the boot log can be asserted against.
#[cfg(feature = "nonos-tool-selftest")]
fn run_tool_selftest() {
    const TESTS: &[(&[u8], &[u8], &str)] = &[
        (b"tool.grex", b"grex\0--version", "grex"),
        (b"tool.tokei", b"tokei\0--version", "tokei"),
        (b"tool.csview", b"csview\0--version", "csview"),
        (b"tool.pastel", b"pastel\0--version", "pastel"),
        (b"tool.jsonxf", b"jsonxf\0-h", "jsonxf"),
        (b"tool.huniq", b"huniq\0--version", "huniq"),
        (b"tool.dotenv-linter", b"dotenv-linter\0--version", "dotenv-linter"),
    ];
    for (service, argv, label) in TESTS {
        boot_log::ok("TOOL-SELFTEST run", label);
        if crate::userspace::tool_capsules::run_embedded_for_kernel(service, argv).is_err() {
            boot_log::error("tool self-test spawn failed");
        }
        // Let the scheduler run the tool to completion before the next one, so
        // its output is not interleaved and the port is free again.
        for _ in 0..4000 {
            crate::sched::yield_now();
        }
        boot_log::ok("TOOL-SELFTEST done", label);
    }
}

#[cfg(not(feature = "nonos-tool-selftest"))]
fn run_tool_selftest() {}

#[cfg(feature = "nonos-capsule-tokio-smoke")]
fn run_tokio_smoke() {
    match crate::userspace::capsule_tokio_smoke::spawn_tokio_smoke_capsule() {
        Ok(()) => boot_log::ok("TOKIO-SMOKE", "capsule spawned"),
        Err(_) => boot_log::error("TOKIO-SMOKE capsule spawn failed"),
    }
}

#[cfg(not(feature = "nonos-capsule-tokio-smoke"))]
fn run_tokio_smoke() {}

fn lower_init_priority() {
    use crate::process::core::{Priority, CURRENT_PID, PROCESS_TABLE};
    use core::sync::atomic::Ordering;
    let pid = CURRENT_PID.load(Ordering::Relaxed);
    if let Some(pcb) = PROCESS_TABLE.find_by_pid(pid) {
        let _irq = crate::interrupts::disable_interrupts_guard();
        *pcb.priority.lock() = Priority::Low;
    }
    super::instance_spawn::adopt_drain_pid(pid);
}

fn yield_after_spawns() {
    for _ in 0..100 {
        crate::sched::yield_now();
    }
}

#[cfg(feature = "capsule-serial-debug")]
fn launch_final_payload() {
    let _ = crate::userspace::capsule_proof_io::spawn_proof_io_capsule();
}

#[cfg(not(feature = "capsule-serial-debug"))]
fn launch_final_payload() {}
