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

//! The tables the wipe walks are taken by the stop's phase, or freed from a
//! halted CPU before they are tried; one that stayed held is not called done.

use super::source::flat;

macro_rules! src {
    ($p:literal) => {
        ($p, include_str!(concat!("../../../../src/", $p)))
    };
}

#[test]
fn each_lock_a_device_stop_needs_goes_by_the_phase() {
    for (path, text, take) in [
        (src!("drivers/pci/config/command_edit.rs"), "lock_to_stop(&COMMAND)"),
        (src!("hardware/broker/claim/quiesce_all.rs"), "lock_to_stop(&CLAIMS)?"),
        (src!("hardware/broker/pci_index.rs"), "read_to_stop(&INDEX)?"),
        (src!("hardware/broker/table/list.rs"), "read_to_stop(&TABLE)?"),
        (src!("hardware/broker/described/quiesce.rs"), "read_to_stop(&DESCRIBED)"),
        (src!("hardware/broker/dma/sd_hosts.rs"), "lock_to_stop(&HOSTS)"),
        (src!("process/core/table/access.rs"), "read_to_stop(&self.inner)"),
        (src!("security/hardening/memory_sanitization/api.rs"), "lock_to_stop(&pcb.memory)"),
    ]
    .map(|((path, text), take)| (path, text, take))
    {
        assert!(flat(text).contains(take), "{path}");
    }
    let port = flat(src!("drivers/pci/config/transport/legacy/dword.rs").1);
    assert_eq!(port.matches("lock_to_stop(&PORT_LOCK)?").count(), 3);
    assert!(!port.contains("PORT_LOCK.lock()"));
}

#[test]
fn a_device_whose_table_was_held_is_not_called_stopped() {
    let all = flat(src!("hardware/broker/claim/quiesce_all.rs").1);
    let missed = all.find("letmissed=crate::smp::missed_locks();").expect("not counted");
    let table = all.find("lock_to_stop(&CLAIMS)?").unwrap();
    let stop = all.find("stop_bus_master_quietly(c.device_id)").expect("not stopped");
    let same = "(crate::smp::missed_locks()==missed).then_some(claims.len())";
    assert!(missed < table && table < stop && stop < all.find(same).expect("not asked"));
}

#[test]
fn the_tables_only_tried_are_freed_from_a_halted_cpu_first() {
    for ((path, text), freed, tried) in [
        (
            src!("hardware/broker/dma/wipe.rs"),
            "free_after_stop(&super::records::RECORDS)",
            "try_each(",
        ),
        (
            src!("hardware/broker/dma/wipe.rs"),
            "free_after_stop(&super::kept::KEPT)",
            "kept::scrub_all(",
        ),
        (src!("memory/phys/quarantine.rs"), "free_after_stop(&HELD)", "HELD.try_lock()"),
        (src!("sys/policy/hostname/wipe.rs"), "STATE.free_after_stop()", "STATE.try_lock()"),
        (src!("log/manager/lifecycle.rs"), "LOGGER.free_after_stop()", "LOGGER.try_lock()"),
    ] {
        let code = flat(text);
        let freed = code.find(freed).unwrap_or_else(|| panic!("{path}: never freed"));
        assert!(code[freed..].contains(tried), "{path}: tried before it is freed");
    }
}
