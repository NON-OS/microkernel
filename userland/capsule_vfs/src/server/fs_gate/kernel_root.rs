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

//! MkFileRoot read for one pid (caller_root.rs): a root that does not fit
//! the stack is asked again at the longest the kernel hands out, and an
//! answer that is not text is no answer.

use alloc::string::String;

use nonos_libc::mk_file_root;

use super::Unanswered;

/// The longest file root the kernel hands out (the local form of MkProcSpawn).
const ROOT_MAX: usize = 4096;
/// The root length most requests are answered within.
const ROOT_SHORT: usize = 256;
/// The answer of MkFileRoot when the root does not fit.
const ERANGE: i64 = -34;

/// The root the kernel answers for `pid`, Unanswered when it cannot say.
pub fn kernel_root(pid: u32) -> Result<Option<String>, Unanswered> {
    with_root(pid, |root| root.map(String::from)).ok_or(Unanswered)
}

/// `with` applied to the file root of `pid`, None when the kernel holds it
/// to none, or None in place of an answer when the kernel cannot say.
fn with_root<T>(pid: u32, with: impl FnOnce(Option<&str>) -> T) -> Option<T> {
    // Most roots fit on the stack; the rare long one is asked again.
    let mut short = [0u8; ROOT_SHORT];
    match mk_file_root(pid, &mut short) {
        Ok(None) => Some(with(None)),
        Ok(Some(n)) => read(&short, n).map(|root| with(Some(root))),
        Err(ERANGE) => {
            let mut long = alloc::vec![0u8; ROOT_MAX];
            match mk_file_root(pid, &mut long) {
                Ok(Some(n)) => read(&long, n).map(|root| with(Some(root))),
                _ => None,
            }
        }
        Err(_) => None,
    }
}

/// The first `n` bytes of `buf` as text, None when they are not.
fn read(buf: &[u8], n: usize) -> Option<&str> {
    buf.get(..n).and_then(|b| core::str::from_utf8(b).ok())
}
