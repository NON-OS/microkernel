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
//! docs/using/build-an-app pages held to the code: its phrase table names every
//! phrase a manifest may use and no other, and the phrases it says a local
//! build can bind are exactly those inside the local ceiling.

use nonos_dev::{bits_of, LOCAL_CEILING, WORDS};

const MANIFEST: &str = include_str!("../../../docs/using/build-an-app-manifest.md");
const PUBLISHING: &str = include_str!("../../../docs/using/build-an-app-publish.md");
const MACHINES: &str = include_str!("../../../docs/using/build-an-app-other-machines.md");

fn backticked(line: &str) -> Vec<&str> {
    line.split('`').skip(1).step_by(2).collect()
}

#[test]
fn the_phrase_table_is_the_manifests_words() {
    let start = MANIFEST.find("| Phrase | What it allows |").expect("the phrase table");
    let rows: Vec<&str> = MANIFEST[start..]
        .lines()
        .skip(2)
        .take_while(|l| l.starts_with('|'))
        .filter_map(|l| backticked(l).first().copied())
        .collect();
    let words: Vec<&str> = WORDS.iter().map(|(w, _)| *w).collect();
    assert_eq!(rows, words);
}

#[test]
fn the_local_phrases_are_the_local_ceiling() {
    let at = MANIFEST
        .find("A build tagged by this machine alone binds at most")
        .expect("the local line");
    let sentence = &MANIFEST[at..at + MANIFEST[at..].find("counting").expect("its end")];
    let joined = sentence.replace('\n', " ");
    let named = backticked(&joined);
    let mut said = 0;
    for phrase in &named {
        let bits = bits_of(phrase).expect("a manifest phrase");
        assert_eq!(bits & !LOCAL_CEILING, 0, "{phrase}");
        said |= bits;
    }
    let inside: Vec<&str> =
        WORDS.iter().filter(|(_, b)| b & !LOCAL_CEILING == 0).map(|(w, _)| *w).collect();
    assert_eq!(named, inside);
    assert_eq!(said, LOCAL_CEILING);
}

const PUBLISH: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/publish.rs");
const PUBLISH_JOB: &str =
    include_str!("../../capsule_terminal/src/command/builtin/dev/publish_job.rs");

/*
 * The lines the guide quotes for `nonos dev publish` are the ones the
 * Terminal writes: the ask, the line of a listing kept, and the refusal
 * of a machine with no TPM.
 */
#[test]
fn the_publish_lines_are_what_the_terminal_says() {
    let at = PUBLISHING.find("## Publish it").expect("the publish section");
    let section = &PUBLISHING[at..];
    assert!(
        section.contains("approve on the screen strip: Publish hello to the Agora (Ctrl+C stops)")
    );
    assert!(
        PUBLISH.contains("approve on the screen strip: Publish {name} to the Agora (Ctrl+C stops)")
    );
    assert!(section.contains("published community.hello under Community, key "));
    assert!(PUBLISH_JOB.contains("\"published {APP_PREFIX}{name} under Community, key {id}...; \\"));
    assert!(section.contains("approve the key in the Marketplace window to install it"));
    assert!(PUBLISH_JOB.contains("approve the key in the Marketplace window to install it"));
    let no_tpm = "no TPM here; the developer key is bound to a TPM, so nothing is listed";
    assert!(section.contains(no_tpm));
    assert!(PUBLISH.contains(no_tpm));
    assert!(section.contains("\", with a TPM quote: its clock links its apps.\""));
    let strip = include_str!("../../../src/security/workbench/ask/describe.rs");
    assert!(strip.contains("b\", with a TPM quote: its clock links its apps.\";"));
}

const RUN: &str = include_str!("../../capsule_terminal/src/command/builtin/dev/run.rs");
const BUILDING: &str = include_str!("../../../docs/using/build-an-app.md");

#[test]
fn the_guide_shows_the_proof_command_the_terminal_knows() {
    assert!(BUILDING.contains("## See what it proves\n\n```\nnonos dev prove hello\n```"));
    assert!(RUN.contains("nonos dev prove NAME   (what its build proves, and what not)"));
    assert!(RUN.contains("Some([b\"dev\", b\"prove\"]) => prove(state, &args[3..]),"));
}

/*
 * The section on another machine names the four files a publish leaves
 * under out/ and the command the Terminal knows.
 */
#[test]
fn the_import_section_names_the_files_and_the_command() {
    use nonos_dev::layout::{listing, program, receipt, trailer};
    let at = MACHINES.find("## Install it on another machine").expect("the import section");
    let section =
        &MACHINES[at..at + MACHINES[at..].find("## On a release image").expect("its end")];
    for f in [program("hello"), trailer("hello"), receipt("hello"), listing("hello")] {
        let name = f.strip_prefix("out/").expect("under out/");
        assert!(section.contains(&format!("`{name}`")), "{name}");
    }
    assert!(section.contains("`out/hello.listing`"));
    assert!(section.contains("nonos dev import hello"));
    assert!(RUN.contains("nonos dev import NAME   (list one published on another machine)"));
}
