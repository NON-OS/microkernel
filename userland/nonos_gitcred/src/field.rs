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

//! What each field may hold, checked at enrolment, at load and at release.
//!
//! The host is the name the TLS certificate is verified for, lowercase, as
//! the URL parser takes it. A path is matched by whole segments, so every
//! spelling that could make two different strings name the same place, or
//! climb out of the prefix, is refused rather than normalised: dot segments,
//! their percent-encodings, an encoded slash, an empty segment.

/// Longest host, as DNS allows and the URL parser takes.
pub const HOST_MAX: usize = 253;
/// Longest path prefix kept with an entry.
pub const PREFIX_MAX: usize = 256;
/// Longest path a release may name.
pub const PATH_MAX: usize = 1024;
/// Longest username.
pub const USER_MAX: usize = 64;
/// Longest token. GitHub's fine-grained tokens are 93 bytes.
pub const TOKEN_MAX: usize = 512;

/// Why a field was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldError {
    Host,
    Path,
    User,
    Token,
}

/// A host: 1 to 253 bytes of lowercase letters, digits, `-` and `.`, with
/// no empty label and no label starting or ending with `-`.
pub fn host(h: &[u8]) -> Result<(), FieldError> {
    if h.is_empty() || h.len() > HOST_MAX {
        return Err(FieldError::Host);
    }
    for label in h.split(|&b| b == b'.') {
        let ok = !label.is_empty()
            && label.len() <= 63
            && label.iter().all(|&b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            && label[0] != b'-'
            && label[label.len() - 1] != b'-';
        if !ok {
            return Err(FieldError::Host);
        }
    }
    Ok(())
}

/// The segments of an absolute path, or a refusal for any spelling this
/// will not match: no leading `/`, an empty segment (`//`, or a trailing
/// `/` other than the root's), `.` or `..`, any `%2e`/`%2f`/`%5c` in either
/// case, a backslash, a `;` (some HTTP stacks read `..;` as `..`), a byte
/// outside printable ASCII, or a path past `max` bytes. The root `/` has no
/// segments.
pub fn split_path(p: &[u8], max: usize) -> Result<impl Iterator<Item = &[u8]> + Clone, FieldError> {
    if p.first() != Some(&b'/') || p.len() > max {
        return Err(FieldError::Path);
    }
    let rest = &p[1..];
    if !rest.iter().all(|&b| (0x21..0x7f).contains(&b) && b != b'\\' && b != b';') {
        return Err(FieldError::Path);
    }
    let lower =
        |w: &[u8]| -> [u8; 3] { [w[0], w[1].to_ascii_lowercase(), w[2].to_ascii_lowercase()] };
    if rest.windows(3).any(|w| matches!(&lower(w), b"%2e" | b"%2f" | b"%5c")) {
        return Err(FieldError::Path);
    }
    let segments = rest.split(|&b| b == b'/').filter(|_| !rest.is_empty());
    for s in segments.clone() {
        if s.is_empty() || s == b"." || s == b".." {
            return Err(FieldError::Path);
        }
    }
    Ok(segments)
}

/// Whether `p` is a path `split_path` accepts.
pub fn path(p: &[u8], max: usize) -> Result<(), FieldError> {
    split_path(p, max).map(|_| ())
}

/// A username: 1 to 64 printable ASCII bytes with no `:`, which would end
/// it early inside `Authorization: Basic base64(user:token)`.
pub fn user(u: &[u8]) -> Result<(), FieldError> {
    let ok = !u.is_empty()
        && u.len() <= USER_MAX
        && u.iter().all(|&b| (0x20..0x7f).contains(&b) && b != b':');
    if ok {
        Ok(())
    } else {
        Err(FieldError::User)
    }
}

/// A token: 1 to 512 printable ASCII bytes. CR, LF and NUL would split or
/// end a header line; anything outside printable ASCII is no token a forge
/// issues.
pub fn token(t: &[u8]) -> Result<(), FieldError> {
    let ok = !t.is_empty() && t.len() <= TOKEN_MAX && t.iter().all(|&b| (0x21..0x7f).contains(&b));
    if ok {
        Ok(())
    } else {
        Err(FieldError::Token)
    }
}

/// Whether `path`'s segments begin with all of `prefix`'s, both checked.
pub fn under(prefix: &[u8], path: &[u8]) -> Result<bool, FieldError> {
    let mut want = split_path(prefix, PREFIX_MAX)?;
    let mut have = split_path(path, PATH_MAX)?;
    loop {
        match (want.next(), have.next()) {
            (None, _) => return Ok(true),
            (Some(w), Some(h)) if w == h => continue,
            _ => return Ok(false),
        }
    }
}
