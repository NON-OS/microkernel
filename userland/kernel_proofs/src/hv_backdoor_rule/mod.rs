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

//! A VMware backdoor call is answered for the vmmouse capsule alone: the
//! rule, and the syscall asking it before it does anything else. The kernel
//! hv_backdoor_rule.rs and hv_backdoor.rs.

#[path = "../../../../src/syscall/microkernel/hv_backdoor_rule.rs"]
mod hv_backdoor_rule;

#[cfg(test)]
mod tests {
    use super::hv_backdoor_rule::caller_may;
    use std::path::Path;

    #[test]
    fn only_the_vmmouse_capsule_may_call() {
        assert!(caller_may(41, 41));
        assert!(!caller_may(42, 41), "another holder of Pio");
        assert!(!caller_may(0, 0), "no vmmouse capsule is alive");
        assert!(!caller_may(41, 0));
    }

    /// The caller is checked first, before its buffer or the call itself.
    #[test]
    fn the_syscall_asks_the_rule_before_it_calls() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../src/syscall/microkernel/hv_backdoor.rs");
        let text = std::fs::read_to_string(path).unwrap();
        let code: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .flat_map(|l| l.chars())
            .filter(|c| !c.is_whitespace())
            .collect();
        let head = "pubfnsys_hv_backdoor(cmd:u64,arg:u64,out:u64)->i64{";
        let body = &code[code.find(head).expect("sys_hv_backdoor") + head.len()..];
        let check = "if!caller.is_some_and(|pid|caller_may(pid,holder)){returnERRNO_PERM;}";
        let at = body.find(check).expect("the caller rule");
        assert!(body.find("hv_backdoor(cmd,arg)").is_some_and(|c| at < c));
        assert!(body.find("validate_user_write").is_some_and(|c| at < c));
        assert!(body.contains("letholder=crate::hardware::vmmouse_capsule::shared_state().pid();"));
    }
}
