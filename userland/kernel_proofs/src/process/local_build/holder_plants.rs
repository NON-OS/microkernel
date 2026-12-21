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

//! The forgeries the review of unit 4a planted against the source pin of
//! the holder token, each as (what, file, the text it replaces or "" to
//! append, the text): holder_pin_tests plants each in a copy of the kernel
//! sources and asks that the pin refuse it.

const ROLE: &str = "userspace/capsule_linux/role_spawn.rs";
const SPEC: &str = "userspace/tool_capsules/spec.rs";
const START: &str = "let start = Start { tool, holder: None, toolchains: None };";
const MARK: &str = "process/core/tool_mark.rs";

pub(super) const PLANTS: [(&str, &str, &str, &str); 13] = [
    (
        "a macro in a new file",
        "userspace/forge.rs",
        "",
        "use crate::userspace::sign_holder::LocalSignHolder;
macro_rules! mk {
    ($t:ty, $f:ident) => { <$t>::$f() };
}
fn forge() -> LocalSignHolder { mk!(LocalSignHolder, terminal) }",
    ),
    (
        "a type alias and an impl of Default",
        "userspace/forge.rs",
        "",
        "pub(crate) type Tok = crate::userspace::sign_holder::LocalSignHolder;
impl Default for Tok {
    fn default() -> Self { Self::terminal() }
}",
    ),
    (
        "a macro in an allowed file",
        ROLE,
        "",
        "macro_rules! mk {
    ($t:ty, $f:ident) => { <$t>::$f() };
}
fn forge() -> LocalSignHolder { mk!(LocalSignHolder, terminal) }",
    ),
    (
        "a macro of another file used here",
        ROLE,
        "",
        "fn forge() -> LocalSignHolder {\n    crate::mk!(LocalSignHolder, terminal)\n}\n",
    ),
    (
        "a transmute",
        ROLE,
        "",
        "fn forge() -> LocalSignHolder {\n    unsafe { core::mem::transmute::<u8, LocalSignHolder>(1) }\n}\n",
    ),
    (
        "a pointer cast",
        ROLE,
        "",
        concat!(
            "fn forge() -> LocalSignHolder {\n    let b: *const u8 = &1u8;\n",
            "    unsafe { core::ptr::read(b.cast::<LocalSignHolder>()) }\n}\n",
        ),
    ),
    (
        "a call split over lines",
        "userspace/capsule_terminal/spawn.rs",
        "",
        "fn forge() -> LocalSignHolder {\n    LocalSignHolder\n        ::\n        terminal\n        ()\n}\n",
    ),
    (
        "a holder forged in a start",
        "kernel_core/process_spawn/capsule_spawn/runner/verified.rs",
        "holder: None",
        "holder: Some(unsafe { core::mem::transmute(1u8) })",
    ),
    (
        "a holder set after the start",
        SPEC,
        START,
        "let mut start = Start { tool, holder: None, toolchains: None };\n        start.holder = forged();",
    ),
    (
        "a holder field on a line of its own",
        SPEC,
        START,
        "let start = Start {\n            tool,\n            holder: forged(),\n            toolchains: None,\n        };",
    ),
    (
        "a third holder given to spawn_role",
        "userspace/capsule_linux/terminal/run.rs",
        "spawn_role(&TERMINAL[slot], None, None)",
        "spawn_role(&TERMINAL[slot], None, forged())",
    ),
    (
        "a held kind moved between records",
        MARK,
        "",
        "pub fn steal(a: &LocalHold, b: &LocalHold) {
    *b.sign_holder.lock() = a.sign_holder.lock().take();
}",
    ),
    ("HeldSign named outside its file", MARK, "", "use super::pcb_hold::HeldSign as Kept;\n"),
];
