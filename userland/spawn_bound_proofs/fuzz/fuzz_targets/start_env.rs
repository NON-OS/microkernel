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

//! Any bytes as the environment a caller hands a start, as a `NAME=VALUE\0`
//! blob and as the words of a start header, read by the kernel rule as it
//! ships (`process/core/start_env.rs`, `start_header.rs`): a blob taken is
//! exactly its entries, each a name, `=` and a value within every bound and
//! no name twice; the header the kernel writes for it reads back as it; and
//! a header of any words is read only by the same rule.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/process/core/argv_bound.rs"]
mod argv_bound;
#[path = "../../../../src/process/core/start_env.rs"]
mod start_env;
#[path = "../../../../src/process/core/start_header.rs"]
mod start_header;

use start_env::{EnvRefused, StartEnv, ENV_BYTES_MAX, ENV_NAME_MAX, ENV_VALUE_MAX, ENV_VARS_MAX};

/// The entries of an environment the rule took hold to it.
fn holds(env: &StartEnv) {
    assert!(env.0.len() <= ENV_VARS_MAX, "{} variables", env.0.len());
    let bytes: usize = env.0.iter().map(|e| e.len() + 1).sum();
    assert!(bytes <= ENV_BYTES_MAX, "{bytes} bytes of variables");
    for (i, e) in env.0.iter().enumerate() {
        let (name, value) = e.split_once('=').expect("an entry has its =");
        let lead = name.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_');
        assert!(lead && name.len() <= ENV_NAME_MAX, "name {name:?}");
        assert!(name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'), "name {name:?}");
        assert!(value.len() <= ENV_VALUE_MAX && !value.contains('\0'));
        let twice = env.0[..i].iter().any(|k| k.split_once('=').is_some_and(|(n, _)| n == name));
        assert!(!twice, "{name} given twice");
    }
}

/// The header the kernel writes for `env` reads back as `env`.
fn round_trip(env: &StartEnv) {
    let words = env.clone().start_words(vec![String::from("arg")]);
    let argv: Vec<&[u8]> = words.iter().map(|w| w.as_bytes()).collect();
    assert_eq!(StartEnv::of_header(&argv).as_ref(), Ok(env), "the header read back");
    assert!(env.fits_beside(0), "the header the rule took does not fit");
}

fuzz_target!(|data: &[u8]| {
    let (pick, rest) = data.split_first().map_or((0, data), |(&p, r)| (p, r));
    if pick % 2 == 0 {
        match StartEnv::parse(rest) {
            Ok(env) => {
                holds(&env);
                let mut blob: Vec<u8> = env.0.join("\0").into_bytes();
                if !env.0.is_empty() {
                    blob.push(0);
                }
                assert_eq!(blob, rest, "the blob taken is not its entries");
                round_trip(&env);
            }
            Err(e) => assert!(matches!(e.errno(), -22 | -7)),
        }
        return;
    }
    // The words of an argv, split on NUL as every route splits them; a
    // leading start header among them when the input begins with one.
    let argv: Vec<&[u8]> = rest.split(|&b| b == 0).collect();
    match StartEnv::of_header(&argv) {
        Ok(env) => {
            holds(&env);
            round_trip(&env);
        }
        Err(EnvRefused::Malformed | EnvRefused::TooBig) => {}
    }
});
