// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Proofs for capsule_acpi's pure parts, on the host, against its own sources.

extern crate alloc;

#[path = "../../capsule_acpi/src/aei/answer.rs"]
pub mod aei_answer;
#[path = "../../capsule_acpi/src/aei/list.rs"]
pub mod aei_list;
#[path = "../../capsule_acpi/src/serial/bus_key.rs"]
pub mod bus_key;
#[path = "../../capsule_acpi/src/cpu/caps.rs"]
pub mod caps;
#[path = "../../capsule_acpi/src/cpu/caps_kernel.rs"]
pub mod caps_kernel;
/// The thermal report rule, at the paths capsule_acpi gives it.
#[path = "../../capsule_acpi/src/cooling"]
pub mod cooling {
    pub mod report_rule;
}
#[cfg(test)]
mod battery_odd_tests;
#[cfg(test)]
mod battery_unread_tests;
#[cfg(test)]
mod cooling_words_tests;
#[cfg(test)]
mod ec_words_tests;
#[cfg(test)]
#[path = "../../capsule_acpi/src/sys/heap_words.rs"]
mod heap_words;
#[cfg(test)]
mod heap_words_tests;
#[cfg(test)]
mod hotplug_words_tests;
#[path = "../../capsule_acpi/src/power/levels_rule.rs"]
pub mod levels_rule;
#[cfg(test)]
mod levels_rule_tests;
#[path = "../../capsule_acpi/src/buttons/lid_rule.rs"]
pub mod lid_rule;
#[cfg(test)]
mod lid_rule_tests;
#[path = "../../capsule_acpi/src/sys/line_frame.rs"]
pub mod line_frame;
#[cfg(test)]
mod line_frame_tests;
pub mod native;
#[path = "../../capsule_acpi/src/power/off/rule.rs"]
pub mod off_rule;
#[cfg(test)]
mod off_words_tests;
#[path = "../../capsule_acpi/src/boot/pass.rs"]
pub mod pass;
#[cfg(test)]
mod plain_words_tests;
#[path = "../../capsule_acpi/src/server/policy.rs"]
pub mod policy;
#[path = "props.rs"]
pub mod props;
#[cfg(test)]
mod prt_words_tests;
#[path = "../../capsule_acpi/src/sys/quota.rs"]
pub mod quota;
#[cfg(test)]
mod quota_tests;
#[path = "../../capsule_acpi/src/aei/rate.rs"]
pub mod rate;
pub mod release;
#[cfg(test)]
#[path = "../../capsule_acpi/src/suspend/s3_words.rs"]
mod s3_words;
#[cfg(test)]
mod s3_words_tests;
#[cfg(test)]
mod storm_words_tests;
#[cfg(test)]
mod suspend_off_tests;
#[cfg(test)]
mod table_words_tests;
#[cfg(test)]
mod typec_backlight_words_tests;
/// The server's numbers, where the mounted sources name them.
pub mod server {
    pub use crate::release::protocol;
}
#[path = "../../capsule_acpi/src/sys"]
pub mod sys {
    pub mod thermal_word;
}
#[path = "../../capsule_acpi/src/dpower/wake_sweep.rs"]
pub mod wake_sweep;

#[cfg(test)]
mod aei_answer_tests;
#[cfg(test)]
mod aei_list_tests;
#[cfg(test)]
mod bus_key_tests;
#[cfg(test)]
mod caps_tests;
#[cfg(test)]
mod native_button_tests;
#[cfg(test)]
mod native_fault_tests;
#[cfg(test)]
mod native_reads;
#[cfg(test)]
mod native_regs_tests;
#[cfg(test)]
mod native_slot_tests;
#[cfg(test)]
mod native_walk_tests;
#[cfg(test)]
mod notify_route_tests;
#[cfg(test)]
mod off_tests;
#[cfg(test)]
mod pass_tests;
#[cfg(test)]
mod policy_group_tests;
#[cfg(test)]
mod policy_table_tests;
#[cfg(test)]
mod policy_tests;
#[cfg(test)]
mod props_tests;
#[cfg(test)]
mod props_write_tests;
#[cfg(test)]
mod rate_tests;
#[cfg(test)]
mod report_rule_tests;
#[cfg(test)]
mod thread_tests;
#[cfg(test)]
mod wake_model;
#[cfg(test)]
mod wake_sweep_tests;
