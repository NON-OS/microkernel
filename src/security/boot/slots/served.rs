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

//! The proof trailers of this boot as `MkBootFacts` serves them past its
//! facts record: selector 1 the kernel's, 2 the loader's, read only, to a
//! holder of AttestRead. The bytes are public. The loader read them off the
//! boot medium, where anyone can read them, and they name the release, not
//! this machine. Nothing else is served through this door: not the kernel
//! image, not the loader image. The caller names a selector and a length,
//! and both are checked here before any byte moves.

/// The facts record; the two trailers.
pub const FACTS: u64 = 0;
pub const KERNEL_TRAILER: u64 = 1;
pub const LOADER_TRAILER: u64 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trailer {
    Kernel,
    Loader,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Served<'a> {
    /// The length alone, to an `out_len` of zero.
    Size(usize),
    /// The whole trailer, into a buffer at least as long.
    Copy(&'a [u8]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Not 1 or 2.
    Selector,
    /// A buffer shorter than the trailer, which is not cut.
    Short,
    /// This boot has no such trailer.
    Missing,
}

/// What selector `selector` with a buffer of `out_len` is answered, with
/// `trailer` giving the bytes of a trailer this boot has.
pub fn serve<'a>(
    selector: u64,
    out_len: u64,
    trailer: impl FnOnce(Trailer) -> Option<&'a [u8]>,
) -> Result<Served<'a>, Refused> {
    let which = match selector {
        KERNEL_TRAILER => Trailer::Kernel,
        LOADER_TRAILER => Trailer::Loader,
        _ => return Err(Refused::Selector),
    };
    let bytes = trailer(which).filter(|b| !b.is_empty()).ok_or(Refused::Missing)?;
    match out_len {
        0 => Ok(Served::Size(bytes.len())),
        n if n < bytes.len() as u64 => Err(Refused::Short),
        _ => Ok(Served::Copy(bytes)),
    }
}
