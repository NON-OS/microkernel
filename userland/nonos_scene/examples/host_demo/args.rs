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

use nonos_scene::encode::Depth;

pub struct Opts {
    pub depth: Depth,
    pub ascii: bool,
    pub seconds: f32,
    pub size: Option<(usize, usize)>,
    pub bench: bool,
    pub keys: bool,
}

pub fn parse() -> Opts {
    let mut o = Opts {
        depth: Depth::True,
        ascii: false,
        seconds: 20.0,
        size: None,
        bench: false,
        keys: false,
    };
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut it = a.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--depth" => {
                o.depth = match it.next().map(String::as_str) {
                    Some("256") => Depth::Ansi256,
                    Some("mono") => Depth::Mono,
                    _ => Depth::True,
                }
            }
            "--ascii" => o.ascii = true,
            "--bench" => o.bench = true,
            "--keys" => o.keys = true,
            "--seconds" => o.seconds = it.next().and_then(|s| s.parse().ok()).unwrap_or(20.0),
            "--size" => o.size = it.next().and_then(|s| size(s)),
            other => {
                eprintln!("host_demo: unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    o
}

fn size(s: &str) -> Option<(usize, usize)> {
    let (c, r) = s.split_once('x')?;
    Some((c.parse().ok()?, r.parse().ok()?))
}

pub fn depth_name(d: Depth) -> &'static str {
    match d {
        Depth::True => "24-bit",
        Depth::Ansi256 => "256-colour",
        Depth::Mono => "mono",
    }
}
