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

//! The broker entries in vector order, indexed by slot.

use x86_64::structures::idt::InterruptStackFrame;

use super::gates::*;

pub type IrqHandler = extern "x86-interrupt" fn(InterruptStackFrame);

pub const ENTRIES: [IrqHandler; super::super::vectors::BROKER_VEC_COUNT] = [
    irq_broker_81,
    irq_broker_82,
    irq_broker_83,
    irq_broker_84,
    irq_broker_85,
    irq_broker_86,
    irq_broker_87,
    irq_broker_88,
    irq_broker_89,
    irq_broker_8a,
    irq_broker_8b,
    irq_broker_8c,
    irq_broker_8d,
    irq_broker_8e,
    irq_broker_8f,
    irq_broker_90,
    irq_broker_91,
    irq_broker_92,
    irq_broker_93,
    irq_broker_94,
    irq_broker_95,
    irq_broker_96,
    irq_broker_97,
    irq_broker_98,
    irq_broker_99,
    irq_broker_9a,
    irq_broker_9b,
    irq_broker_9c,
    irq_broker_9d,
    irq_broker_9e,
    irq_broker_9f,
    irq_broker_a0,
    irq_broker_a1,
    irq_broker_a2,
    irq_broker_a3,
    irq_broker_a4,
    irq_broker_a5,
    irq_broker_a6,
    irq_broker_a7,
    irq_broker_a8,
    irq_broker_a9,
    irq_broker_aa,
    irq_broker_ab,
    irq_broker_ac,
    irq_broker_ad,
    irq_broker_ae,
    irq_broker_af,
    irq_broker_b0,
    irq_broker_b1,
    irq_broker_b2,
    irq_broker_b3,
    irq_broker_b4,
    irq_broker_b5,
    irq_broker_b6,
    irq_broker_b7,
    irq_broker_b8,
    irq_broker_b9,
    irq_broker_ba,
    irq_broker_bb,
    irq_broker_bc,
    irq_broker_bd,
    irq_broker_be,
    irq_broker_bf,
    irq_broker_c0,
];
