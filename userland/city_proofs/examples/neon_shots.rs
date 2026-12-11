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
//! The pictures of the neon city drawn from a real NEVL log: the whole city,
//! halfway in, its busiest district, the agent that wrote last, the town
//! hall and plant, and the harbour, each at 1280x720 and 1920x1080, a
//! minute after the last record of the log. Every element drawn comes from the
//! log. Run as
//!
//!   DEMO_SHOTS=<dir> cargo run --release --example neon_shots -- <log.nevl>
//!
//! with a log `city_feed` wrote from real work, such as a repository
//! history (`city_feed git <repo> <log.nevl>`).

#[path = "../../demo_screen_proofs/tests/screens/png.rs"]
mod png;

use std::process::ExitCode;

use city_neon::iso::TILE;
use city_neon::Neon;
use nonos_city::world::layout::{block_origin, HARBOUR_BLOCK};
use nonos_city::City;
use nonos_eventlog::LogReader;

/// The city after every record of `log`, or why the log does not read.
fn city_of(log: &[u8]) -> Result<City, String> {
    let mut city = City::new();
    for record in LogReader::new(log).map_err(|e| format!("the log's header: {}", e.says()))? {
        city.apply(&record.map_err(|e| format!("a record: {}", e.says()))?);
    }
    Ok(city)
}

fn busiest(city: &City) -> Option<(i64, i64)> {
    let d = (0..city.districts.len()).max_by_key(|&d| city.districts[d].buildings)?;
    let (bx, by) = block_origin(city.districts[d].block);
    Some((bx as i64 * TILE + TILE * 7 / 2, by as i64 * TILE + TILE * 7 / 2))
}

fn shoot(city: &City, now: u64, (name, at, out, k): (&str, (i64, i64), u32, usize)) {
    for (w, h) in [(1280, 720), (1920, 1080)] {
        let mut n = Neon::new();
        n.render(city, now, at, out, w / k, h / k);
        let mut px = vec![0xFF00_0000u32; w * h];
        n.present(&mut px, w, (w, h), (0, 0), k);
        png::save(&format!("{name}_{w}x{h}"), &px, w as u32);
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let ([path], Ok(_)) = (&args[..], std::env::var("DEMO_SHOTS")) else {
        eprintln!("usage: DEMO_SHOTS=<dir> neon_shots <log.nevl>");
        return ExitCode::FAILURE;
    };
    let city =
        match std::fs::read(path).map_err(|e| format!("{path}: {e}")).and_then(|l| city_of(&l)) {
            Ok(city) => city,
            Err(why) => {
                eprintln!("{why}");
                return ExitCode::FAILURE;
            }
        };
    let Some(district) = busiest(&city) else {
        eprintln!("{path}: the log builds no district");
        return ExitCode::FAILURE;
    };
    let now = city.t_ms + 60_000;
    let last = city
        .agents
        .iter()
        .max_by_key(|a| a.moved_ms)
        .map(|a| city_neon::crowd::door(&city, a.building, a.id, now));
    let (hx, hy) = block_origin(HARBOUR_BLOCK);
    let harbour = (hx as i64 * TILE + TILE * 3, hy as i64 * TILE + TILE * 7 / 2);
    let mid = TILE * 4;
    let mut shots = vec![
        ("neon_whole", (mid, mid), 2, 2),
        ("neon_half", district, 1, 2),
        ("neon_district", district, 0, 3),
        ("neon_landmarks", city_neon::hall::middle(), 1, 2),
        ("neon_harbour", harbour, 0, 3),
    ];
    if let Some(at) = last {
        shots.push(("neon_agent", at, 0, 4));
    }
    for shot in shots {
        shoot(&city, now, shot);
    }
    println!(
        "{path}: {} buildings, {} districts, {} agents, {} ships; drawn at {} ms",
        city.buildings.len(),
        city.districts.len(),
        city.agents.len(),
        city.ships.len(),
        now
    );
    ExitCode::SUCCESS
}
