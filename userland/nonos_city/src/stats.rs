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
//! The city in numbers, for the heads-up display: every figure is counted
//! from the state of the city, which is counted from records.

use crate::world::City;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stats {
    pub agents: u32,
    pub working: u32,
    pub buildings: u32,
    pub districts: u32,
    pub capsules: u32,
    pub refusals: u64,
    pub load_permille: u16,
    pub engine: bool,
    pub ships: u32,
    pub approvals: u32,
    pub peers: u32,
    pub records: u64,
}

impl Stats {
    pub fn of(city: &City) -> Stats {
        Stats {
            agents: city.agents.len() as u32,
            working: city.agents.iter().filter(|a| a.building.is_some() && !a.halted).count()
                as u32,
            buildings: city.buildings.len() as u32,
            districts: city.districts.len() as u32,
            capsules: city.capsules.iter().filter(|c| c.exited_ms.is_none()).count() as u32,
            refusals: city.refusals,
            load_permille: city.power.load_permille,
            engine: city.power.from_engine,
            ships: city.ships.len() as u32,
            approvals: city.hall.approvals,
            peers: city.agora.peers.len() as u32,
            records: city.records,
        }
    }
}
