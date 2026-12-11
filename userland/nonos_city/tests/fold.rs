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
//! The fold: what each record does to the city, record by record.

use nonos_city::world::{layout, ENGINE_STALE_MS, SPARKS_KEPT};
use nonos_city::City;
use nonos_eventlog::*;

fn edit(task: u32, agent: u16, path: &str, added: u32, removed: u32) -> Event<'_> {
    Event::Edit(Edit { task, agent, added, removed, size: 10, path })
}

#[test]
fn edits_raise_one_building_per_file_and_track_its_lines() {
    let mut c = City::new();
    c.apply_event(1, &edit(1, 0, "src/a.rs", 50, 0));
    c.apply_event(2, &edit(1, 0, "src/a.rs", 5, 20));
    c.apply_event(3, &edit(1, 1, "src/b.rs", 7, 0));
    assert_eq!(c.buildings.len(), 2);
    assert_eq!((c.buildings[0].lines, c.buildings[0].edits, c.buildings[0].born_ms), (35, 2, 1));
    assert_eq!(c.districts.len(), 1);
    assert_eq!(c.agents.iter().map(|a| a.building).collect::<Vec<_>>(), [Some(0), Some(1)]);
}

#[test]
fn a_full_district_opens_a_new_block_of_the_same_name() {
    let mut c = City::new();
    let names: Vec<String> = (0..50).map(|i| format!("lib/x/f{i}.rs")).collect();
    names.iter().for_each(|p| c.apply_event(1, &edit(1, 0, p, 1, 0)));
    assert_eq!(c.districts.len(), 2);
    assert_eq!(c.districts[1].name, "lib/x");
    assert_eq!(c.districts[1].block, layout::FIRST_DISTRICT + 1);
    assert_eq!(c.buildings[49].tile, layout::FIRST_PLOT);
}

#[test]
fn a_rezoned_task_builds_in_its_new_district() {
    let mut c = City::new();
    let rezone = Command { op: CommandOp::Rezone, agent: 0, task: 9, arg: "net" };
    c.apply_event(1, &Event::Command(rezone));
    c.apply_event(2, &edit(9, 0, "src/a.rs", 1, 0));
    c.apply_event(3, &edit(8, 0, "src/b.rs", 1, 0));
    let names: Vec<&str> = c.districts.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["net", "src"]);
}

#[test]
fn a_killed_capsule_ends_and_its_plot_is_free_again() {
    let mut c = City::new();
    let start = |pid| {
        Event::CapsuleStart(CapsuleStart { pid, caps: 0, measurement: [0; 32], capsule: "x" })
    };
    c.apply_event(1, &start(5));
    c.apply_event(2, &start(6));
    let kill = Refusal { pid: 5, syscall: 1, killed: true, capsule: "x" };
    c.apply_event(3, &Event::Refusal(kill));
    assert!(c.capsules[0].killed && c.capsules[0].exited_ms == Some(3));
    assert_eq!((c.sparks.len(), c.sparks[0].capsule), (1, Some(0)));
    c.apply_event(4, &start(7));
    assert_eq!(c.capsules[2].plot, c.capsules[0].plot);
}

#[test]
fn sparks_keep_only_the_latest() {
    let mut c = City::new();
    for t in 0..(SPARKS_KEPT as u64 + 10) {
        c.apply_event(
            t,
            &Event::Refusal(Refusal { pid: 1, syscall: 2, killed: false, capsule: "" }),
        );
    }
    assert_eq!(c.sparks.len(), SPARKS_KEPT);
    assert_eq!(c.sparks[0].t_ms, 10);
}

#[test]
fn the_engine_holds_the_plant_until_it_goes_quiet() {
    let mut c = City::new();
    let load = |p| Event::ComputeLoad(ComputeLoad { busy_permille: p, processes: 1, mem_kb: 1 });
    let engine = EngineStats {
        load_permille: 900,
        tokens_per_s_milli: 1,
        ctx_used: 0,
        ctx_max: 1,
        mem_mib: 1,
        model: "m",
    };
    c.apply_event(0, &load(100));
    c.apply_event(10, &Event::EngineStats(engine));
    c.apply_event(20, &load(200));
    assert_eq!((c.power.load_permille, c.power.from_engine), (900, true));
    c.apply_event(10 + ENGINE_STALE_MS, &load(300));
    assert_eq!((c.power.load_permille, c.power.from_engine), (300, false));
}

#[test]
fn a_programs_latest_receipt_is_kept_by_its_elf() {
    let mut c = City::new();
    let first = Receipt { id: [1; 32], elf_digest: [9; 32], admission: Admission::LocalBuild };
    let again = Receipt { id: [2; 32], ..first };
    let other = Receipt { id: [3; 32], elf_digest: [8; 32], admission: Admission::Vendor };
    for (t, r) in [(1, first), (2, other), (3, again)] {
        c.apply_event(t, &Event::Receipt(r));
    }
    assert_eq!(c.receipts.len(), 2);
    assert_eq!(c.receipts[&[9; 32]], again, "the later receipt for an ELF replaces the earlier");
    assert_eq!(c.receipts[&[8; 32]].admission, Admission::Vendor);
}
