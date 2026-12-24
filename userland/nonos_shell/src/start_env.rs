// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The environment a shell hands a program it starts: the variables marked
//! exported, then the `NAME=VALUE` words typed in front of the command for
//! that start alone. A variable set but not exported stays in the shell, so
//! nothing leaves it by default. Held to the rule of the kernel
//! (src/process/core/start_env.rs), whose bounds these mirror, kept equal by
//! scripts/check_argv_bound.py.

use alloc::vec::Vec;

use crate::session::{is_name, MAX_VALUE, MAX_VARS, VAR_REFUSED};

/// The longest variable name a start carries.
pub const ENV_NAME_MAX: usize = 64;
/// The longest value a start carries.
pub const ENV_VALUE_MAX: usize = 1024;
/// The most variables one start carries.
pub const ENV_VARS_MAX: usize = 256;
/// The most bytes the variables of one start take as `NAME=VALUE\0` words.
pub const ENV_BYTES_MAX: usize = 16384;
/// Said when the environment of a start would pass a bound of the kernel.
pub const ENV_REFUSED: &[u8] = b"env: a start is held to 256 variables, 16384 bytes in all";
/// Said when `export` names no variable that is set.
pub const EXPORT_UNSET: &[u8] = b"export: no such variable";
/// Said when a word is no variable name.
pub const NOT_A_NAME: &[u8] = b"shell: not a variable name";

// The kernel bounds, so a value the shell holds always fits a start.
const _: () = assert!(MAX_VALUE == ENV_VALUE_MAX);

/// `word` as the name and value of `NAME=VALUE`, for a name a start carries.
#[must_use]
pub fn assignment(word: &[u8]) -> Option<(&[u8], &[u8])> {
    let eq = word.iter().position(|&b| b == b'=')?;
    let (name, value) = (word.get(..eq)?, word.get(eq + 1..)?);
    is_var_name(name).then_some((name, value))
}

/// The name rule of every variable a shell sets: a name a start carries.
#[must_use]
pub fn is_var_name(name: &[u8]) -> bool {
    is_name(name) && name.len() <= ENV_NAME_MAX
}

/// Sets `name` to `value` within the bounds of a session; a variable keeps
/// its value when one would pass.
///
/// # Errors
/// `VAR_REFUSED` past `MAX_VALUE` or `MAX_VARS`.
pub fn assign(
    vars: &mut Vec<(Vec<u8>, Vec<u8>)>,
    name: &[u8],
    value: &[u8],
) -> Result<(), &'static [u8]> {
    if value.len() > MAX_VALUE {
        return Err(VAR_REFUSED);
    }
    let full = vars.len() >= MAX_VARS;
    match vars.iter_mut().find(|(k, _)| k.as_slice() == name) {
        Some(slot) => slot.1 = value.to_vec(),
        None if full => return Err(VAR_REFUSED),
        None => vars.push((name.to_vec(), value.to_vec())),
    }
    Ok(())
}

/// `export NAME=VALUE` sets and marks a variable, `export NAME` marks one
/// that is set.
///
/// # Errors
/// `NOT_A_NAME`, `EXPORT_UNSET`, or `VAR_REFUSED` from `assign`.
pub fn export(
    vars: &mut Vec<(Vec<u8>, Vec<u8>)>,
    exported: &mut Vec<Vec<u8>>,
    word: &[u8],
) -> Result<(), &'static [u8]> {
    let name = match assignment(word) {
        Some((name, value)) => assign(vars, name, value).map(|()| name)?,
        None if !is_var_name(word) => return Err(NOT_A_NAME),
        // Every value went in through `assign`, held to MAX_VALUE, which the
        // assert above keeps equal to ENV_VALUE_MAX.
        None if vars.iter().any(|(k, _)| k.as_slice() == word) => word,
        None => return Err(EXPORT_UNSET),
    };
    if !exported.iter().any(|k| k.as_slice() == name) {
        exported.push(name.to_vec());
    }
    Ok(())
}

/// The `NAME=VALUE` words a start is given: each exported variable that is
/// set, in the order it was set, with `extra` replacing one of its name or
/// added after them.
///
/// # Errors
/// `ENV_REFUSED` past a bound of the kernel.
pub fn environment(
    vars: &[(Vec<u8>, Vec<u8>)],
    exported: &[Vec<u8>],
    extra: &[(Vec<u8>, Vec<u8>)],
) -> Result<Vec<Vec<u8>>, &'static [u8]> {
    let given = vars.iter().filter(|(k, _)| exported.contains(k));
    let kept = given.filter(|(k, _)| !extra.iter().any(|(e, _)| e == k));
    let (mut words, mut bytes) = (Vec::new(), 0usize);
    for (name, value) in kept.chain(extra.iter()) {
        let word = [name.as_slice(), b"=", value.as_slice()].concat();
        let size = word.len().checked_add(1).ok_or(ENV_REFUSED)?;
        bytes = bytes.checked_add(size).ok_or(ENV_REFUSED)?;
        if value.len() > ENV_VALUE_MAX || words.len() >= ENV_VARS_MAX || bytes > ENV_BYTES_MAX {
            return Err(ENV_REFUSED);
        }
        words.push(word);
    }
    Ok(words)
}

/// The words as `MkToolRun` takes them: each followed by a NUL.
#[must_use]
pub fn env_blob(words: &[Vec<u8>]) -> Vec<u8> {
    words.iter().flat_map(|w| w.iter().copied().chain([0])).collect()
}
