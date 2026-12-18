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

//! Every template `nonos dev new` copies has a manifest `nonos dev` takes,
//! naming its own language and needing only to run, keep its files and reach
//! the file service: its output and its files go through services, and a
//! process that looks one up without IPC is ended. The template once needed
//! no IPC, and was admitted, then killed at its first read.

use nonos_dev::{bits_of, parse, Language};

const TEMPLATES: [(&str, Language); 4] = [
    (include_str!("../templates/rust/app.manifest"), Language::Rust),
    (include_str!("../templates/c/app.manifest"), Language::C),
    (include_str!("../templates/go/app.manifest"), Language::Go),
    (include_str!("../templates/python/app.manifest"), Language::Python),
];

#[test]
fn each_template_manifest_reads_and_asks_for_nothing_more() {
    let least = bits_of("run").unwrap()
        | bits_of("talk to system services").unwrap()
        | bits_of("keep its own files").unwrap();
    for (text, lang) in TEMPLATES {
        let m = parse(text.as_bytes()).unwrap();
        assert_eq!((m.name.as_str(), m.language), ("app-name", lang));
        assert_eq!((m.required, m.optional), (least, 0), "{}", lang.word());
    }
}

#[test]
fn the_rust_template_builds_for_the_nonos_target() {
    let config = include_str!("../templates/rust/cargo-config.toml");
    assert!(config.contains(&format!("target = \"{}\"", nonos_dev::TARGET)));
    assert!(config.contains("rustflags = [\"-Zunstable-options\"]"));
}
