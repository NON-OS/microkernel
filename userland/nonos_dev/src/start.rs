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
//! The start blob the Terminal hands the kernel, for `nonos dev run` and
//! for a load through the installer, in the form nonos-std reads back
//! (toolchain/nonos-std/sys/process/nonos.rs, `start_blob`): the version
//! word, the working directory, the environment as `env=` words, the end of
//! the header, then the arguments, NUL-separated.

use alloc::vec::Vec;

/// The kernel bound on the blob (ARGV_BYTES_MAX).
pub const ARGV_MAX: usize = 32768;

/// The room the kernel keeps beside a header for the `hwcap=` and `hwcap2=`
/// words it puts there on aarch64, on every arch
/// (`src/process/core/start_header.rs`, held equal by `scripts/check_argv_bound.py`),
/// so a blob the kernel would refuse with E2BIG is refused here.
const HWCAP_WORDS: usize = "hwcap=".len() + 17 + "hwcap2=".len() + 17;
const HEADED_MAX: usize = ARGV_MAX - HWCAP_WORDS;

/// The kernel bound on the words of the blob (`ARGV_WORDS_MAX`); a header
/// keeps two of them free for those hwcap words.
pub const WORDS_MAX: usize = 1024;

/// The blob for a program started in `cwd` with `env` (its `NAME=VALUE`
/// words, which the kernel checks) and `args` (its name first); None when a
/// word holds a NUL, the blob passes `ARGV_MAX`, or its words `WORDS_MAX`,
/// less the room of the hwcap words with a header. With no `cwd` and no `env` there is no header, so a load through
/// the installer that is given nothing sends the arguments it sent before
/// the header existed.
pub fn start_blob(cwd: Option<&[u8]>, env: &[&[u8]], args: &[&[u8]]) -> Option<Vec<u8>> {
    let cwd_word = cwd.map(|cwd| [&b"cwd="[..], cwd].concat());
    let env_words: Vec<Vec<u8>> = env.iter().map(|e| [&b"env="[..], e].concat()).collect();
    let mut words: Vec<&[u8]> = Vec::new();
    let headed = cwd_word.is_some() || !env_words.is_empty();
    if headed {
        words.push(b"\x01nonos-start/1");
        words.extend(cwd_word.as_deref());
        words.extend(env_words.iter().map(Vec::as_slice));
        words.push(b"\x01");
    }
    words.extend_from_slice(args);
    if words.iter().any(|w| w.contains(&0)) {
        return None;
    }
    let (bytes, count) = if headed { (HEADED_MAX, WORDS_MAX - 2) } else { (ARGV_MAX, WORDS_MAX) };
    let blob = words.join(&0u8);
    (blob.len() <= bytes && words.len() <= count).then_some(blob)
}

/// The line `nonos dev run` says when the kernel refuses to start `name`
/// with `rc`: a release Terminal holds no ProcessSpawn (EPERM); a program
/// the ELF loader does not map (ENOEXEC) is named as such, since a new tag
/// cannot change it; a start the kernel does not admit (EACCES) is either a
/// machine whose Setup kept to NONOS software, which runs nothing built here,
/// or a tag made by another build or on another machine. The Terminal cannot
/// tell the two apart, so it names both; the boot log says which.
pub fn run_refused(name: &str, rc: i64) -> alloc::string::String {
    match rc {
        -1 => alloc::string::String::from(
            "nonos dev run: the Terminal holds no ProcessSpawn on this image",
        ),
        -8 => alloc::format!(
            "nonos dev run: the kernel cannot load out/{name} as a program; its reason is on the boot log"
        ),
        -13 => alloc::format!(
            "nonos dev run: the kernel did not admit {name}: Setup may run only NONOS software here (Installed software: Also software installed here), or its tag is not of this build or machine; run nonos dev build {name}"
        ),
        -11 => alloc::string::String::from("nonos dev run: too many programs of this Terminal are running"),
        e => alloc::format!("nonos dev run: refused ({e})"),
    }
}
