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

//! The manifest of an app, as a person writes it and as `nonos dev ask`
//! rewrites it. Any bytes are read whole or refused, never a panic; a
//! manifest that reads needs `run` and holds no phrase in both lists; and
//! for every phrase, an ask that succeeds writes a manifest that reads back
//! as the same app with that phrase moved to `may ask for` and nothing else
//! changed, while an ask on bytes that do not read is refused.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_dev::{ask, bits_of, parse, NotAsked, WORDS};

fuzz_target!(|data: &[u8]| {
    let read = parse(data);
    if let Ok(m) = &read {
        let run = bits_of("run").unwrap_or(0);
        assert_eq!(m.required & run, run);
        assert_eq!(m.required & m.optional, 0);
    }
    for (phrase, bit) in WORDS {
        match (ask(data, phrase), &read) {
            (Ok((out, after)), Ok(before)) => {
                assert_eq!(parse(out.as_bytes()).as_ref(), Ok(&after));
                assert_eq!((&after.name, after.language), (&before.name, before.language));
                assert_eq!(after.optional, before.optional | bit);
                assert_eq!(after.required, before.required & !bit);
            }
            (Ok(_), Err(_)) => panic!("an ask on a manifest that does not read"),
            (Err(NotAsked::Manifest(_)), _) | (Err(_), Ok(_)) => {}
            (Err(e), Err(_)) => panic!("{e:?} before the manifest was read"),
        }
    }
});
