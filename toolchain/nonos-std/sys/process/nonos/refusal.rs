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

//! Why MkProcSpawn refused a program, by the errno it answered: one fixed
//! line for each errno the call gives (the kernel side is
//! src/syscall/microkernel/proc_spawn/errno.rs), so the error a refused
//! spawn returns says what that errno stands for instead of one line for
//! all of them. A line says no more than its errno does: EACCES is also the
//! answer for every failure to install an admitted program, so its line
//! names both. The serial log of the kernel carries the detail of a refused
//! capability set or attestation. Pure, so the host proofs hold it to the
//! errnos the kernel answers (userland/std_pal_proofs).

/// The line for an errno this table does not know.
pub(crate) const UNNAMED: &str = "MkProcSpawn refused the program";

macro_rules! refused {
    ($why:literal) => {
        concat!("MkProcSpawn refused the program: ", $why)
    };
}

/// The line for `rc`, the negative errno MkProcSpawn answered.
pub(crate) fn reason(rc: i64) -> &'static str {
    match rc {
        -1 => refused!("a reserved name, or capabilities past this process or the local ceiling"),
        -2 => refused!("the pack of its tool tree holds no image of that name"),
        -3 => refused!("it was killed while it was installed"),
        -7 => refused!("the environment of its start header passes a bound"),
        -8 => refused!("it is not an image the loader maps"),
        -11 => refused!("this process has as many children, or sits as deep, as it may"),
        -12 => refused!("the kernel has no memory to hold its files"),
        -13 => refused!("not admitted on this boot, or the kernel did not install it"),
        -14 => refused!("a file of the request is not readable memory"),
        -16 => refused!("every endpoint pair its manifest declares is live"),
        -22 => refused!("bad manifest, arguments, file root or environment, an empty or huge file"),
        -95 => refused!("a copy of a program that registers its service"),
        _ => UNNAMED,
    }
}
