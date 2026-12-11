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

//! Error messages from direct members of a JSON-RPC response object.

/// A response with an error member. The exact message is available only
/// when the member has an error object with a plain string message.
pub enum RpcError<'a> {
    /// An error object with its direct, unescaped message.
    Message(&'a [u8]),
    /// An error member without a recognized message shape.
    Unnamed,
}

/// Return a direct error member and its message, if present. Content in
/// successful results or nested data cannot supply a message.
pub fn rpc_error(object: &[u8]) -> Option<RpcError<'_>> {
    let error = member(object, b"error")?;
    Some(error_message(error).map_or(RpcError::Unnamed, RpcError::Message))
}

fn error_message(error: &[u8]) -> Option<&[u8]> {
    let value = member(error, b"message")?.strip_prefix(b"\"")?;
    let end = value.iter().position(|&b| b == b'"')?;
    let (message, rest) = value.split_at(end);
    let tail = rest.get(1..)?.trim_ascii_start();
    if !matches!(tail.first(), Some(b',' | b'}')) || message.contains(&b'\\') {
        return None;
    }
    Some(message)
}

/// Find the value following a direct member name. Ignores names in nested
/// containers and in strings. The caller checks the value shape it needs.
fn member<'a>(object: &'a [u8], name: &[u8]) -> Option<&'a [u8]> {
    let object = object.trim_ascii_start().strip_prefix(b"{")?;
    let mut depth = 0usize;
    let mut quoted_at: Option<usize> = None;
    let mut escaped = false;
    for (offset, byte) in object.iter().copied().enumerate() {
        let next = offset.checked_add(1)?;
        if let Some(start) = quoted_at {
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                quoted_at = None;
                if depth == 0 && object.get(start..offset)? == name {
                    let tail = object.get(next..)?.trim_ascii_start();
                    if let Some(value) = tail.strip_prefix(b":") {
                        return Some(value.trim_ascii_start());
                    }
                }
            }
            continue;
        }
        match byte {
            b'"' => quoted_at = Some(next),
            b'{' | b'[' => depth = depth.checked_add(1)?,
            b'}' | b']' => depth = depth.checked_sub(1)?,
            _ => {}
        }
    }
    None
}
