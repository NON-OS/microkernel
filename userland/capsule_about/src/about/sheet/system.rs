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

//! The image, the machine under it and the devices the kernel counted.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::system_text::{count, display, load, memory, power, uptime};
use super::Kind::{Problem, Text, Value};
use super::{row, words, Group, Row, Sheet};
use crate::about::data::aggregate_words::aggregate;
use crate::about::data::census::{self, VALUE};
use crate::about::data::display::{announced_display, primary_dimensions};
use crate::about::data::machine::{battery_state, boot_aggregate, boot_census};
use crate::about::data::{build, layout, present, product, runtime, uptime as clock};
use crate::about::format::trimmed;

/// The lines of the census: eleven classes and the summary, with room.
const CENSUS: usize = 2048;
const UNREAD: &str = "Not readable";

pub fn system(dma: Option<&'static [u8]>, disk: Option<&'static [u8]>) -> Sheet {
    let groups = vec![
        Group { caption: "", rows: image() },
        Group { caption: "Running now", rows: machine(dma, disk) },
        Group { caption: "Devices", rows: devices() },
        Group { caption: "Where code and memory lie", rows: space() },
    ];
    Sheet { title: "System", note: words(product::TAGLINE).into(), groups, text: "" }
}

fn image() -> Vec<Row> {
    vec![
        row("Version", words(trimmed(build::VERSION)), Value),
        row("Commit", words(build::GIT_SHA), Value),
        row("Built with", words(build::TOOLCHAIN), Value),
        row("Processor", words(build::ARCH), Value),
        programs(),
        row("Home", words(product::HOMEPAGE), Text),
    ]
}

/// Whether every program manifest was proved at once before init.
fn programs() -> Row {
    let (said, look) = aggregate(boot_aggregate());
    row("Programs proved at boot", said, if look { Problem } else { Text })
}

fn machine(dma: Option<&'static [u8]>, disk: Option<&'static [u8]>) -> Vec<Row> {
    let said = |v: Option<String>| v.unwrap_or_else(|| UNREAD.into());
    let now = runtime::sample();
    let now = now.as_ref();
    let mut rows = vec![
        row("On for", said(clock::read_millis().map(uptime)), Text),
        row("Programs running", said(now.map(count)), Value),
        row("Memory in use", said(now.map(memory)), Value),
        row("Load over 1, 5 and 15 minutes", said(now.map(load)), Value),
        row("Power", power(battery_state()), Text),
        row("Display", said(primary_dimensions().map(display)), Value),
        row("Drawn through", words(present::path(announced_display())), Value),
    ];
    rows.extend(dma.map(|w| row("Device memory", words(w), Problem)));
    rows.extend(disk.map(|w| row("Boot disk", words(w), Problem)));
    rows
}

/// What the kernel counted at boot against what came up. Before it has said
/// so, one line says that and nothing is guessed.
fn devices() -> Vec<Row> {
    let mut text = [0u8; CENSUS];
    let n = match usize::try_from(boot_census(&mut text)) {
        Ok(0) => return vec![row("Census", "Being taken", Text)],
        Ok(n) => n.min(CENSUS),
        Err(_) => return vec![row("Census", UNREAD, Text)],
    };
    text[..n].split(|b| *b == b'\n').filter_map(device).collect()
}

fn device(line: &[u8]) -> Option<Row> {
    let mut said = [0u8; VALUE];
    let (label, n) = census::row(line, &mut said)?;
    let value = words(&said[..n]);
    let kind = if value.contains("issing") { Problem } else { Text };
    Some(row(words(label), value, kind))
}

fn space() -> Vec<Row> {
    vec![
        row("Kernel base", words(layout::KERNEL_BASE), Value),
        row("Memory map", words(layout::DIRECTMAP), Value),
        row("Size of the map", words(layout::DIRECTMAP_SIZE), Value),
        row("Programs", words(layout::CAPSULE_RING), Value),
        row("Kernel image", words(layout::IMAGE_KIND), Value),
    ]
}
