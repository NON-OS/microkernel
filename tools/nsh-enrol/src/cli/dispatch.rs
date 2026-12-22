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

//! Which subcommand a command line names, and its arguments parsed.

use nsh_enrol::Error;

const USAGE: &str =
    "usage: nsh-enrol keygen | challenge | body | sign | show | inspect | client-policy | credential | activated | files-pin (see the README)";

pub fn run(argv: &[String]) -> Result<(), Error> {
    let (cmd, rest) = argv.split_first().ok_or(Error::Usage(USAGE.into()))?;
    let a = super::args::Args::parse(rest)?;
    match cmd.as_str() {
        "keygen" => super::keygen::run(&a),
        "challenge" => super::challenge::run(&a),
        "body" => super::make::body(&a),
        "sign" => super::sign::sign(&a),
        "show" => super::sign::show(&a),
        "inspect" => super::inspect::run(&a),
        "client-policy" => super::client_policy::run(&a),
        "credential" => super::credential::make(&a),
        "activated" => super::credential::activated(&a),
        "files-pin" => super::files_pin::run(&a),
        _ => Err(Error::Usage(USAGE.into())),
    }
}
