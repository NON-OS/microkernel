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

//! Check raw device proof entries and optional independently supplied constraints.

mod report;
mod request;
mod statement;

use constant_time_eq::constant_time_eq_32;
use nonos_proof_abi::decode_device;

use crate::cli::Output;
use crate::run::Reader;

use report::{render, Check, Entry};
use request::{Options, Request};
use statement::Publics;

/// Maximum encoded size of a raw device proof entry.
pub const MAX_ENTRY: usize = nonos_proof_abi::DEVICE_MAX;

pub(super) fn command(args: &[String], read: Reader, json: bool) -> Output {
    let bounded = |path: &str| {
        let bytes = read(path)?;
        if bytes.len() > MAX_ENTRY {
            return Err(format!("{path} is larger than {MAX_ENTRY} bytes"));
        }
        Ok(bytes)
    };
    let read = &bounded;
    match Request::parse(args).and_then(|req| req.load(read)) {
        Ok((options, paths)) => {
            let entries = paths.iter().map(|path| check(path, read, &options)).collect::<Vec<_>>();
            render(json, &entries, None)
        }
        Err(reason) => render(json, &[], Some(reason)),
    }
}

fn check(path: &str, read: Reader, options: &Options) -> Entry {
    let checked = read(path).and_then(|bytes| {
        decode_device(&bytes).ok_or_else(|| "invalid NZKDPRF1 device entry".to_string())
    });
    let (statement, proof) = match checked {
        Ok(decoded) => decoded,
        Err(reason) => return Entry::unreadable(path, reason),
    };
    let publics = Publics::from(statement);
    let status = compare(options, &publics).unwrap_or_else(|| {
        match nonos_device_attest::verify(&statement, &proof) {
            Ok(()) => Check::Verified,
            Err(_) => Check::Failed("device-proof", 404, "device STARK proof refused"),
        }
    });
    Entry { path: path.into(), publics: Some(publics), status }
}

fn compare(options: &Options, publics: &Publics) -> Option<Check> {
    [
        (options.boot_root, &publics.boot_root, "boot-root", 401, "boot root differs"),
        (options.kernel_root, &publics.kernel_root, "kernel-root", 402, "kernel root differs"),
        (options.nonce, &publics.context, "nonce", 403, "device context differs"),
    ]
    .into_iter()
    .find_map(|(expected, actual, stage, code, reason)| {
        expected
            .filter(|root| !constant_time_eq_32(root, actual))
            .map(|_| Check::Failed(stage, code, reason))
    })
}
