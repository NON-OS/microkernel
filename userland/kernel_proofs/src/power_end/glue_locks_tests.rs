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

//! No lock is waited for without end past the stop: each file the wipe runs
//! through takes its locks by the phase, and none of them logs or allocates.

use super::source::flat;

macro_rules! src {
    ($p:literal) => {
        ($p, include_str!(concat!("../../../../src/", $p)))
    };
}

/// The files whose every line runs past the stop alone.
const PAST_THE_STOP: [(&str, &str); 14] = [
    src!("security/hardening/memory_sanitization/shutdown_wipe.rs"),
    src!("security/hardening/memory_sanitization/wipe_order.rs"),
    src!("security/hardening/memory_sanitization/kernel_stacks.rs"),
    src!("security/hardening/memory_sanitization/user_range.rs"),
    src!("security/zerostate/panic_wipe.rs"),
    src!("hardware/broker/claim/quiesce_all.rs"),
    src!("hardware/broker/dma/wipe.rs"),
    src!("memory/paging/manager/api/scrub.rs"),
    src!("memory/paging/manager/address_space/scrub.rs"),
    src!("crypto/application/vault/zeroize.rs"),
    src!("sys/policy/hostname/wipe.rs"),
    src!("kernel_core/init/framebuffer/wipe.rs"),
    src!("arch/power/enter.rs"),
    src!("arch/power/stranded.rs"),
];

#[test]
fn nothing_past_the_stop_waits_logs_or_allocates() {
    let waits = [".lock()", ".read()", ".write()", "lock_responsive(", "claims()"];
    let heap = ["Vec<", "vec!", "format!", ".collect()", "Box::", ".clone()", ".clear()"];
    let logs = ["log::info!", "log::warn!", "log::error!", "log_info!", "random_u64"];
    for (path, text) in PAST_THE_STOP {
        let code = flat(text);
        for banned in waits.iter().chain(&heap).chain(&logs) {
            assert!(!code.contains(&flat(banned)), "{path}: {banned}");
        }
    }
}

#[test]
fn a_line_past_the_stop_is_written_whether_or_not_com1_is_free() {
    let core = flat(src!("sys/serial/core.rs").1);
    assert!(core.contains(
        "let_guard=ifcrate::smp::stop_begun(){brief_lock()}else{\
         lock_usable().then(||SERIAL_LOCK.lock())};f()"
    ));
    assert!(core.contains("super::fatal::brief(tries,&LOST,||SERIAL_LOCK.try_lock())"));
}

#[test]
fn a_cpu_serves_its_last_round_before_it_halts() {
    let ipi = flat(src!("smp/ipi_handler.rs").1);
    for handler in ["handle_stop_ipi()->!{", "handle_panic_ipi()->!{"] {
        let at = ipi.find(handler).expect(handler) + handler.len();
        assert!(ipi[at..].starts_with("serve_last_round();"), "{handler}");
    }
    assert!(ipi
        .contains("fnserve_last_round(){crate::memory::paging::manager::handle_shootdown_ipi();}"));
    let waits = flat(src!("memory/paging/manager/shootdown/abandoned.rs").1);
    assert!(waits.contains("||!crate::smp::cpu_never_answers(cpu){continue;}"));
    let halted = flat(src!("smp/panic_ipi.rs").1);
    assert!(halted.contains("spins+=1;super::serve::serve_shootdowns();"));
}
