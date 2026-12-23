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

//! The rows an update shows say that it leaves a tools partition as it is,
//! and say nothing of one on a disk that has none.

#[path = "common/entropy.rs"]
mod entropy;
#[path = "common/fake_vfs.rs"]
mod fake_vfs;
#[path = "common/files.rs"]
mod files;
#[path = "common/install_run.rs"]
mod install_run;
#[path = "common/install_target.rs"]
mod install_target;
#[path = "common/keep_disk.rs"]
mod keep_disk;
#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/tools_install.rs"]
mod tools_install;
#[path = "common/tools_keep.rs"]
mod tools_keep;
#[path = "common/tools_started.rs"]
mod tools_started;
#[path = "common/tools_stick.rs"]
mod tools_stick;

use nonos_disk::{describe_keep, gather, Installed, Plan, StoreImage};
use nonos_disk::{MIN_DISK_SECTORS, TOOLS_SECTORS};
use nonos_policy_proto::setup_record::Answers;

fn labels(found: &Installed) -> Vec<&'static str> {
    let mut v = fake_vfs::FakeVfs::default();
    let answers = Answers::decode(b"NSA1\x02\xfb\0").expect("answers");
    v.put("/nonos/setup/answers", &answers.encode());
    let carried = gather(&mut v);
    let f = files::files();
    let image = files::image(&f);
    let plan = Plan::keep(found, &image, carried.store.clone(), entropy::ENTROPY).expect("a plan");
    describe_keep(&plan, &carried).into_iter().map(|r| r.label).collect()
}

#[test]
fn the_rows_name_the_toolchains_only_where_there_are_some() {
    let (_, with) = tools_keep::tools_disk(MIN_DISK_SECTORS + TOOLS_SECTORS);
    let (_, without) = keep_disk::installed(MIN_DISK_SECTORS, StoreImage::empty(), 2);
    assert!(labels(&with).contains(&"toolchains"));
    assert!(!labels(&without).contains(&"toolchains"));
}
