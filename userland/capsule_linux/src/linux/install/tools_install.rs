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

//! `install nonos-<tool>`: an in-tree tool the image does not carry, or a
//! the program of source recipe (deb:nonos-<tool> in the Debian family), from
//! the NONOS package mirror this image was built for (NONOS_PACKAGE_MIRROR,
//! name:port, from nonos.toml linux_packages). The content is fetched
//! through the network the person chose, held to the pin of the market, and
//! placed like any package: written into the tree, vouched for, recorded so
//! it can be run and taken out again. Proof files are not part of it, so the
//! trust it is run under is the same as that of any installed package. A
//! content the install medium holds, held to the same pin, is taken from
//! there with no mirror (stick.rs).

use nonos_libc::slice::bytes::debug_line;

use super::auth::Verified;
use super::http::reach::reachable;
use super::http::resume::whole;
use super::mirror::parse;
use super::place::all::unpack;
use super::stick::{self, From};
use super::stick_read;
use super::tools::{content_path, PREFIX};
use super::Why;

pub fn install(tool: &str, pin: &[u8; 32]) -> Result<(), Why> {
    // The install medium first (stick.rs): a content there that is the one the
    // market pins installs with no mirror and no network.
    let mut asked = Ok(());
    let got = stick::content(pin, |from| match from {
        From::Medium => {
            let held = stick_read::content(pin);
            // The store and the window say it copies from the stick, not the network.
            if held.is_some() {
                let _ = nonos_libc::mk_app_install_copying();
            }
            held
        }
        From::Network => fetched(tool, pin).map_err(|why| asked = Err(why)).ok(),
    });
    let content = match (got, asked) {
        (Some((content, From::Medium)), _) => {
            say(b"[LINUX] the tool is on the install medium: nothing fetched\n");
            content
        }
        (Some((content, From::Network)), _) => content,
        (None, Err(why)) => return Err(why),
        (None, Ok(())) => {
            say(b"[LINUX] the tool is not the one the market listed\n");
            super::refuse::tell(tool, "", "it is not the one the market listed");
            return Err(Why::PACKAGE);
        }
    };
    say(b"[LINUX] provenance Verified: the market's pin matches\n");
    // Held to the pin of the signed index above, so these are authenticated bytes.
    let files = Verified::checked(content);
    // A program built for glibc brings the Debian packages its content pins.
    super::deb::install_needs(&files, tool)?;
    let listing = alloc::format!("{PREFIX}{tool}");
    unpack(&files, &listing, true, false).map(|_| ())
}

/// The content from the NONOS package mirror, unchecked: stick::content
/// holds it to the pin.
fn fetched(tool: &str, pin: &[u8; 32]) -> Result<alloc::vec::Vec<u8>, Why> {
    let Some(at) = option_env!("NONOS_PACKAGE_MIRROR").filter(|m| !m.is_empty()) else {
        say(b"[LINUX] this image was built without a NONOS package mirror\n");
        return Err(Why::NO_MIRROR);
    };
    let (name, port, _) = parse(at);
    reachable(name)?;
    let path = content_path(pin);
    whole(name, port, name, &path).ok_or_else(|| {
        if super::http::gone::was(&path) {
            say(b"[LINUX] the mirror does not have the tool the market listed\n");
            super::refuse::tell(tool, "", "not on the mirror yet");
            return Why::NOT_ON_MIRROR;
        }
        say(b"[LINUX] the tool did not download\n");
        super::refuse::tell(tool, "", "it did not download");
        Why::PACKAGE
    })
}

fn say(line: &[u8]) {
    let _ = debug_line(line.as_ref());
}
