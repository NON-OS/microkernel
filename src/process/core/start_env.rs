// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The environment a start hands a program, and the one rule every route
//! holds it to. It travels only as `env=NAME=VALUE` words in the start header
//! (`start_header.rs`) that nonos-std and crt1 read back; the kernel keeps
//! none (ADR 0004, environment page). Pure, for the host proofs.

use alloc::{string::String, vec::Vec};

/// The longest variable name.
pub const ENV_NAME_MAX: usize = 64;
/// The longest value, the most one shell variable holds.
pub const ENV_VALUE_MAX: usize = 1024;
/// The most variables one start carries; a cargo build script has about 50.
pub const ENV_VARS_MAX: usize = 256;
/// The most bytes of the `NAME=VALUE\0` words, 8 times a cargo build script.
pub const ENV_BYTES_MAX: usize = 16384;

/// Why an environment was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvRefused {
    /// A bad name, no `=`, a value not UTF-8, or a name given twice. A value
    /// holds no NUL: every route splits its words on NUL first.
    Malformed,
    /// Past the value, count or byte bound.
    TooBig,
}

impl EnvRefused {
    /// The Linux errno: EINVAL for a malformed variable, E2BIG past a bound.
    #[must_use]
    pub fn errno(self) -> i64 {
        match self {
            Self::Malformed => -22,
            Self::TooBig => -7,
        }
    }
}

/// An environment that holds to the rule, as its `NAME=VALUE` entries.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct StartEnv(pub(super) Vec<String>);

impl StartEnv {
    /// Parses a caller blob of `NAME=VALUE\0` words; the empty blob is none.
    ///
    /// # Errors
    /// `Malformed` or `TooBig` when the blob breaks the rule.
    pub fn parse(blob: &[u8]) -> Result<Self, EnvRefused> {
        match blob.split_last() {
            None => Ok(Self::default()),
            Some(_) if blob.len() > ENV_BYTES_MAX => Err(EnvRefused::TooBig),
            Some((&0, words)) => entries(words.split(|&b| b == 0)).map(Self),
            Some(_) => Err(EnvRefused::Malformed),
        }
    }
}

// One rule for both forms: the words of a caller blob and of a header.
pub(super) fn entries<'a>(
    items: impl Iterator<Item = &'a [u8]>,
) -> Result<Vec<String>, EnvRefused> {
    let (mut kept, mut bytes) = (Vec::<String>::new(), 0usize);
    for item in items {
        let size = item.len().checked_add(1).ok_or(EnvRefused::TooBig)?;
        bytes = bytes.checked_add(size).ok_or(EnvRefused::TooBig)?;
        if kept.len() >= ENV_VARS_MAX || bytes > ENV_BYTES_MAX {
            return Err(EnvRefused::TooBig);
        }
        let eq = item.iter().position(|&b| b == b'=').ok_or(EnvRefused::Malformed)?;
        let name = item.get(..eq).unwrap_or(&[]);
        let value = item.get(eq..).and_then(|v| v.get(1..)).unwrap_or(&[]);
        if !is_name(name) || kept.iter().any(|k| k.as_bytes().get(..=eq) == item.get(..=eq)) {
            return Err(EnvRefused::Malformed);
        }
        if value.len() > ENV_VALUE_MAX {
            return Err(EnvRefused::TooBig);
        }
        kept.push(String::from(core::str::from_utf8(item).map_err(|_| EnvRefused::Malformed)?));
    }
    Ok(kept)
}

fn is_name(n: &[u8]) -> bool {
    matches!(n.first(), Some(c) if c.is_ascii_alphabetic() || *c == b'_')
        && n.len() <= ENV_NAME_MAX
        && n.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
}
