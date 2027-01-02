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

//! Kernel setup: the choices a person makes for this machine, after the
//! loader has checked the kernel and before the kernel starts
//! (docs/boot/kernel-setup.md). `table` holds every line, `machine` what a
//! boot locks, `model` the values being edited, `flow` what a key does and
//! `saved` the record between boots; none of them touches the firmware. The
//! rest reads and writes it.

mod choose;
mod early;
mod facts;
pub mod flow;
mod iommu;
mod keys;
pub mod machine;
mod measure;
pub mod model;
mod raise;
mod review;
mod run;
pub mod saved;
mod screen;
mod start;
mod store;
pub mod table;

pub use choose::{choose, Chosen};
pub use early::{
    ask, asked, default_action, default_wait_s, dma_consent, early, harden, keeps_nothing,
    menu_always, raised, switch_dma, will_raise,
};
pub use iommu::listed as lists_iommu;
pub use measure::measure;
