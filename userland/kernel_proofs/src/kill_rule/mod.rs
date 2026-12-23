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

//! Who may end a process with MkKill: the kernel's rule, included by path,
//! over every request it can be asked, and the call asking it before it ends
//! anything.

#[path = "../../../../src/syscall/microkernel/kill_rule.rs"]
pub mod kill_rule;

#[cfg(test)]
mod tests {
    use super::kill_rule::{may_kill, KillAsk};

    const CALL: &str = include_str!("../../../../src/syscall/microkernel/kill.rs");
    const CORE: &str = include_str!("../../../../src/services/registry/core_service.rs");

    #[test]
    fn a_core_service_ends_for_admin_alone_and_any_other_as_before() {
        for bits in 0..32u8 {
            let b = |n: u8| bits & (1 << n) != 0;
            let ask =
                KillAsk { parent: b(0), supervises: b(1), control: b(2), admin: b(3), core: b(4) };
            let want = if ask.core {
                ask.admin
            } else {
                ask.parent || ask.supervises || ask.control || ask.admin
            };
            assert_eq!(may_kill(ask), want, "{ask:?}");
        }
        let core =
            KillAsk { parent: true, supervises: true, control: true, admin: false, core: true };
        assert!(
            !may_kill(core),
            "ProcessControl, parenthood or supervision alone never ends a core service"
        );
    }

    #[test]
    fn the_call_asks_the_rule_before_it_ends_anything() {
        let asked = CALL.find("if !may_kill(ask) {").expect("the rule asked");
        let refused = CALL[asked..].find("return ERRNO_PERM;").map(|i| i + asked).expect("EPERM");
        let ended = CALL.find("crate::process::exit::teardown(target").expect("the teardown");
        assert!(asked < refused && refused < ended);
        assert!(CALL.contains("core: crate::services::registry::owns_core_service(group),"));
        assert!(CALL.contains("admin: held(Capability::Admin),"));
        assert!(CALL.contains("control: held(Capability::ProcessControl),"));
        let owns = CORE
            .find("pub(crate) fn owns_core_service(group: u32) -> bool {")
            .expect("the core check");
        assert!(
            CORE[owns..].contains("RESERVED_NAMES"),
            "core is the names the registry keeps for them"
        );
    }
}
