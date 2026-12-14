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

//! The terminal `nonos dev` calls: no kernel here grants a capability,
//! signs a local build or spawns a program, so each call says so as the
//! kernel does when it has no such call, under libc names and signatures.

const ENOSYS: i64 = -38;

/// libc dev_grant.rs: the tag a grant is asked under.
pub const DEV_TAG_LEN: usize = 72;

pub fn mk_dev_grant_confirm(_code: u32) -> i64 {
    ENOSYS
}

pub fn mk_dev_grant_request(
    _elf: &[u8],
    _tag: &[u8; DEV_TAG_LEN],
    _ceiling: u64,
    _unit: u64,
) -> i64 {
    ENOSYS
}

pub fn mk_local_sign_len(_elf: &[u8], _caps: u64) -> i64 {
    ENOSYS
}

pub fn mk_local_sign(_elf: &[u8], _caps: u64, _out: &mut [u8]) -> i64 {
    ENOSYS
}

/// libc slice/spawn.rs: a signed program and its spawn.
pub mod spawn {
    pub struct Signed<'a> {
        pub elf: &'a [u8],
        pub cert: &'a [u8],
        pub manifest: &'a [u8],
        pub trailer: &'a [u8],
    }

    pub fn proc_spawn(_program: &Signed<'_>, _caps: u64, _args: &[u8], _stdio: u32) -> i64 {
        super::ENOSYS
    }
}

/// libc slice/spawn_release.rs: a program from another machine and its
/// start in the release form.
pub mod spawn_release {
    #[derive(Clone, Copy)]
    pub struct Release<'a> {
        pub elf: &'a [u8],
        pub root: &'a [u8],
        pub trailer: &'a [u8],
    }

    pub fn release_spawn(_program: &Release<'_>, _caps: u64, _args: &[u8], _stdio: u32) -> i64 {
        super::ENOSYS
    }
}
