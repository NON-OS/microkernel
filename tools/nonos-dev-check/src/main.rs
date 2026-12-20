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

//! `nonos-dev-check APP_DIR`: what `nonos dev build` will say of the app in
//! APP_DIR, before it goes to the machine. Exit 0 with the digests a build
//! records, or 1 with the line the Terminal would print.

use std::path::Path;
use std::process::ExitCode;

use nonos_dev_check::{check_dir, hex};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [dir] = args.as_slice() else {
        eprintln!("usage: nonos-dev-check APP_DIR");
        return ExitCode::from(2);
    };
    match check_dir(Path::new(dir)) {
        Ok(c) => {
            println!("{}: builds here as a {} app", c.manifest.name, c.manifest.language.word());
            println!("recipe {}", hex(&c.recipe));
            println!("tree   {}", hex(&c.tree));
            println!("sources {} bytes as an archive", c.archive.len());
            ExitCode::SUCCESS
        }
        Err(line) => {
            println!("{line}");
            ExitCode::from(1)
        }
    }
}
